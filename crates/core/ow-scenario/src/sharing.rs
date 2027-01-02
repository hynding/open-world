//! What of a scenario a server takes from a player.
//!
//! A challenge a player made is run by a server they may not own, and shown
//! to people they do not know. So it holds places, a vehicle and times, and
//! nothing that acts on the world: no script and no rules.
//!
//! A mission a player made may do more, within bounds: it has people and
//! things, pays and hands things over, and has the weather change and the
//! ground shake. What of that a server does for people who do not own it is
//! for [`Scenario::leave_out`].

use crate::{Effect, Goal, MAX_TALK_CHARS, Need, Scenario, distance_m};

/// The most text of a scenario that is taken from a player, in bytes.
pub const MAX_SHARED_BYTES: usize = 16 * 1024;
/// The most steps one may have.
const MAX_STEPS: usize = 64;
/// The longest title and the longest line of a step, in characters.
pub const MAX_TITLE_CHARS: usize = 40;
const MAX_STEP_CHARS: usize = 120;
/// The longest short name, in bytes.
const MAX_ID_BYTES: usize = 64;
/// The most vehicles one may put out.
const MAX_VEHICLES: usize = 4;
/// The longest an attempt may take, in seconds.
const MAX_LIMIT_S: f64 = 7_200.0;
/// How far from the start a place may be, in metres.
const MAX_REACH_M: f64 = 100_000.0;
/// How far from the start a vehicle may stand, in metres.
const MAX_VEHICLE_FROM_START_M: f64 = 2_000.0;
/// How large a place may be, in metres.
const PLACE_M: std::ops::RangeInclusive<f64> = 2.0..=200.0;
/// How high above the ground an attempt may begin, in metres.
const MAX_ALOFT_M: f64 = 6_000.0;

/// The most people a mission that a player made has.
pub const MAX_CAST: usize = 12;
/// The most things to find in one.
pub const MAX_THINGS: usize = 12;
/// The most sights to take pictures of in one.
pub const MAX_SIGHTS: usize = 12;
/// The most objects to mend or to keep whole in one.
pub const MAX_OBJECTS: usize = 12;
/// The most teams of one.
pub const MAX_TEAMS: usize = 4;
/// The most tasks side by side in one of its scenes.
pub const MAX_TASKS: usize = 12;
/// The most vehicles that stand ready in one.
pub const MAX_MISSION_VEHICLES: usize = 6;
/// The most scenes of one.
pub const MAX_MISSION_STEPS: usize = 40;
/// The most endings of one, and the most ways it can go wrong.
pub const MAX_ENDINGS: usize = 6;
/// The most that goes on meanwhile in one.
pub const MAX_WHENS: usize = 24;
/// The most ways on from one of its scenes beside doing what that asks.
pub const MAX_WAYS: usize = 5;
/// The most answers in one of its talks: a list has nine lines to choose from.
pub const MAX_ANSWERS: usize = 6;
/// The most that is done at once in one.
pub const MAX_ALL_EFFECTS: usize = 8;
/// The most that one answer asks for.
pub const MAX_NEEDS: usize = 3;
/// The most that one comes after, in facts.
pub const MAX_FACTS: usize = 12;
/// The most one pays or costs at once, in cents.
const MAX_PAY_CENTS: i64 = 100_000;
/// The most of an item that it gives, takes or asks for at once.
const MAX_COUNT: u32 = 50;
/// The most points scored at once, and the most to reach.
const MAX_POINTS: i64 = 1_000;
/// The most cars to see through a junction.
const MAX_CARS: f64 = 200.0;
/// How large a sight may be and how high above the ground its middle, in metres.
const MAX_SIGHT_M: f64 = 400.0;
/// The longest anything in one waits, in seconds.
const MAX_WAIT_S: f64 = 7_200.0;
/// How far from its start a vehicle of one may stand, in metres: the ground there is asked for
/// as it begins.
const MAX_MISSION_VEHICLE_M: f64 = 5_000.0;

impl Scenario {
    /// Reads a challenge or a mission that a player made, or says in words
    /// for that player why it is not taken: anything but a timed course of
    /// places, with a vehicle or without, or a mission within bounds is
    /// refused.
    pub fn from_player(text: &str) -> Result<Self, String> {
        if text.len() > MAX_SHARED_BYTES {
            return Err("The challenge is too long".to_owned());
        }
        let scenario =
            Self::parse(text).map_err(|error| format!("The challenge does not read: {error}"))?;
        match scenario.not_for_players() {
            Some(problem) => Err(problem.to_owned()),
            None => Ok(scenario),
        }
    }

    /// Why a server would not take the scenario from a player, if it would not.
    fn not_for_players(&self) -> Option<&'static str> {
        if !self.script.is_empty() || !self.rules.is_empty() {
            return Some("A challenge with a script or rules of its own cannot be shared");
        }
        let is_plain = |letter: char| letter.is_ascii_alphanumeric() || letter == '-';
        if self.id.len() > MAX_ID_BYTES || !self.id.chars().all(is_plain) {
            return Some("The short name of the challenge is not letters, digits and dashes");
        }
        let has_controls = |text: &str| text.chars().any(char::is_control);
        if self.title.trim().is_empty()
            || self.title.chars().count() > MAX_TITLE_CHARS
            || has_controls(&self.title)
            || has_controls(&self.author)
            || self.author.chars().count() > MAX_TITLE_CHARS
        {
            return Some("The name of the challenge is missing or too long");
        }
        if self.steps.len() > MAX_STEPS
            || self
                .steps
                .iter()
                .any(|step| step.text.chars().count() > MAX_STEP_CHARS || has_controls(&step.text))
        {
            return Some("The challenge has too many steps, or too much to say about one");
        }
        if self.is_mission() {
            return self.no_mission_for_players();
        }
        if self.timing.limit_s.is_none_or(|limit| limit > MAX_LIMIT_S) {
            return Some("The challenge has no time limit, or one of over two hours");
        }
        let Some(start) = self.start else {
            return Some("The challenge does not say where it begins");
        };
        if start.aloft_m.is_some_and(|aloft_m| aloft_m > MAX_ALOFT_M) {
            return Some("The challenge begins too high up");
        }
        let from = (start.latitude_deg, start.longitude_deg);
        let is_near = |step: &crate::Step| match step.goal {
            Goal::Reach {
                latitude_deg,
                longitude_deg,
                within_m,
                ..
            } => {
                latitude_deg.abs() <= 90.0
                    && longitude_deg.abs() <= 180.0
                    && PLACE_M.contains(&within_m)
                    && distance_m(from, (latitude_deg, longitude_deg)) <= MAX_REACH_M
            }
            _ => true,
        };
        if !self.steps.iter().all(is_near) {
            return Some("A place of the challenge is too far from its start, or of no fit size");
        }
        let stands_near = |prop: &crate::Prop| {
            distance_m(from, (prop.latitude_deg, prop.longitude_deg)) <= MAX_VEHICLE_FROM_START_M
        };
        if self.props.len() > MAX_VEHICLES || !self.props.iter().all(stands_near) {
            return Some("The challenge has too many vehicles, or one too far from its start");
        }
        None
    }

    /// Why a server would not take the mission from a player, if it would not, beside what is
    /// wrong with any scenario.
    fn no_mission_for_players(&self) -> Option<&'static str> {
        let plot = &self.plot;
        if plot.cast.len() > MAX_CAST
            || plot.things.len() > MAX_THINGS
            || plot.sights.len() > MAX_SIGHTS
            || plot.objects.len() > MAX_OBJECTS
            || plot.teams.len() > MAX_TEAMS
            || plot.endings.len() > MAX_ENDINGS
            || plot.failures.len() > MAX_ENDINGS
            || plot.whens.len() > MAX_WHENS
            || self.steps.len() > MAX_MISSION_STEPS
            || self.props.len() > MAX_MISSION_VEHICLES
        {
            return Some("There is more in the mission than one from a player may have");
        }
        let facts = plot.after.iter().flatten().chain(&plot.supposing);
        if facts.count() > MAX_FACTS {
            return Some("The mission comes after too many others");
        }
        let Some(start) = self.start else {
            return Some("The mission does not say where it begins");
        };
        if start.aloft_m.is_some_and(|aloft_m| aloft_m > MAX_ALOFT_M) {
            return Some("The mission begins too high up");
        }
        let too_long = |text: &str, most: usize| {
            text.chars().count() > most || text.chars().any(char::is_control)
        };
        let names = (plot.cast.iter().map(|it| &it.name))
            .chain(plot.things.iter().map(|it| &it.name))
            .chain(plot.sights.iter().map(|it| &it.name))
            .chain(plot.objects.iter().map(|it| &it.name))
            .chain(plot.teams.iter().map(|it| &it.name));
        let told = (plot.endings.iter().map(|it| &it.text))
            .chain(plot.failures.iter().map(|it| &it.text))
            .chain(
                self.steps
                    .iter()
                    .flat_map(|it| &it.tasks)
                    .map(|it| &it.text),
            )
            .chain(std::iter::once(&plot.hail));
        if names
            .into_iter()
            .any(|name| too_long(name, MAX_TITLE_CHARS))
            || told.into_iter().any(|text| too_long(text, MAX_STEP_CHARS))
        {
            return Some("A name or a line in the mission is too long");
        }
        let from = (start.latitude_deg, start.longitude_deg);
        let is_near = |at: (f64, f64)| {
            at.0.abs() <= 90.0 && at.1.abs() <= 180.0 && distance_m(from, at) <= MAX_REACH_M
        };
        let goal_fits = |goal: Goal| match goal {
            Goal::Reach {
                latitude_deg,
                longitude_deg,
                within_m,
                ..
            }
            | Goal::Arrive {
                latitude_deg,
                longitude_deg,
                within_m,
                ..
            }
            | Goal::Escort {
                latitude_deg,
                longitude_deg,
                within_m,
                ..
            } => is_near((latitude_deg, longitude_deg)) && PLACE_M.contains(&within_m),
            Goal::Wait(seconds)
            | Goal::Sprint(seconds)
            | Goal::Near { for_s: seconds, .. }
            | Goal::Seen { for_s: seconds, .. }
            | Goal::Defend { for_s: seconds, .. } => seconds <= MAX_WAIT_S,
            Goal::Direct {
                latitude_deg,
                longitude_deg,
                cars,
            } => is_near((latitude_deg, longitude_deg)) && cars <= MAX_CARS,
            Goal::Score(points) => points <= MAX_POINTS as f64,
            _ => true,
        };
        let effect_fits = |effect: &Effect| match effect {
            Effect::Pay(cents) => cents.abs() <= MAX_PAY_CENTS,
            Effect::Give(_, count) | Effect::Take(_, count) => *count <= MAX_COUNT,
            Effect::Send(_, latitude_deg, longitude_deg) => {
                is_near((*latitude_deg, *longitude_deg))
            }
            Effect::Score(points) => points.abs() <= MAX_POINTS,
            Effect::Tell(line) | Effect::Message(_, line) => !too_long(line, MAX_TALK_CHARS),
            _ => true,
        };
        let need_fits = |need: &Need| match need {
            Need::Item(_, count) => *count <= MAX_COUNT,
            _ => true,
        };
        let do_fit = |effects: &[Effect]| {
            effects.len() <= MAX_ALL_EFFECTS && effects.iter().all(effect_fits)
        };
        let steps_fit = self.steps.iter().all(|step| {
            let mut answers = step.talk.iter().flat_map(|talk| &talk.answers);
            goal_fits(step.goal)
                && do_fit(&step.effects)
                && step.ways.len() <= MAX_WAYS
                && step.tasks.len() <= MAX_TASKS
                && (step.tasks.iter()).all(|task| {
                    goal_fits(task.goal) && do_fit(&task.effects) && task.needs.len() <= MAX_NEEDS
                })
                && (step.ways.iter()).all(|way| {
                    goal_fits(way.goal) && do_fit(&way.effects) && way.needs.len() <= MAX_NEEDS
                })
                && (step.talk.iter().flat_map(|talk| &talk.says))
                    .all(|line| line.needs.len() <= MAX_NEEDS)
                && answers.all(|answer| {
                    do_fit(&answer.effects)
                        && answer.needs.len() <= MAX_NEEDS
                        && answer.needs.iter().all(need_fits)
                })
        });
        let whens_fit = (plot.whens.iter()).all(|when| {
            goal_fits(when.goal) && do_fit(&when.effects) && when.needs.len() <= MAX_NEEDS
        });
        if !steps_fit || !whens_fit || !plot.endings.iter().all(|it| do_fit(&it.effects)) {
            return Some("Something in the mission is too far off, too much or too many");
        }
        let stands = (plot
            .cast
            .iter()
            .map(|it| (it.latitude_deg, it.longitude_deg)))
        .chain((plot.things.iter()).map(|it| (it.latitude_deg, it.longitude_deg)))
        .chain((plot.sights.iter()).map(|it| (it.latitude_deg, it.longitude_deg)))
        .chain((plot.objects.iter()).map(|it| (it.latitude_deg, it.longitude_deg)));
        if !stands.into_iter().all(is_near) {
            return Some("Somebody or something of the mission is too far from its start");
        }
        let sight_fits =
            |it: &crate::Sight| it.size_m <= MAX_SIGHT_M && it.up_m.abs() <= MAX_SIGHT_M;
        if !plot.sights.iter().all(sight_fits) {
            return Some("A sight of the mission is too large or too high up");
        }
        let far_m = |prop: &crate::Prop| distance_m(from, (prop.latitude_deg, prop.longitude_deg));
        if self
            .props
            .iter()
            .any(|it| far_m(it) > MAX_MISSION_VEHICLE_M)
        {
            return Some("A vehicle of the mission is too far from its start");
        }
        None
    }

    /// Leaves out of a mission what it would do to a world that is not its player's alone:
    /// where not `for_all`, the weather, the hour and what happens around them, which everybody
    /// there shares; where not `rewards`, what it pays and what it hands over for good at its
    /// end. Returns whether there was any of either.
    pub fn leave_out(&mut self, for_all: bool, rewards: bool) -> (bool, bool) {
        let mut left_out = (false, false);
        let mut thin = |effects: &mut Vec<Effect>, is_end: bool| {
            effects.retain(|effect| {
                let is_for_all = matches!(
                    effect,
                    Effect::Weather(_) | Effect::Hour(_) | Effect::Happen(_)
                );
                let is_reward = match effect {
                    Effect::Pay(cents) => *cents > 0,
                    Effect::Give(..) => is_end,
                    _ => false,
                };
                left_out.0 |= is_for_all && !for_all;
                left_out.1 |= is_reward && !rewards;
                !(is_for_all && !for_all || is_reward && !rewards)
            });
        };
        for step in &mut self.steps {
            thin(&mut step.effects, false);
            for answer in step.talk.iter_mut().flat_map(|talk| &mut talk.answers) {
                thin(&mut answer.effects, false);
            }
            for way in &mut step.ways {
                thin(&mut way.effects, false);
            }
            for task in &mut step.tasks {
                thin(&mut task.effects, false);
            }
        }
        for when in &mut self.plot.whens {
            thin(&mut when.effects, false);
        }
        for ending in &mut self.plot.endings {
            thin(&mut ending.effects, true);
        }
        let whens = &mut self.plot.whens;
        whens.retain(|when| !when.effects.is_empty() || when.next.is_some());
        left_out
    }

    /// What of the scenario times depend on: all but what it is called, who
    /// made it and what its times are worth. Times of two scenarios can be
    /// set against each other where this is the same.
    pub fn course(&self) -> Self {
        Self {
            title: self.id.clone(),
            author: String::new(),
            tried_s: None,
            timing: crate::Timing::default(),
            ..self.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DASH: &str = "scenario dash\ntitle Dash\nauthor Ann\nstart 34.01 -118.5 90\n\
                        limit 90\nmedal gold 30\ntried 29.5\nplace car 34.01 -118.5 90 on 12\n\
                        step reach 34.01 -118.5 5 | Go to the start line.\n\
                        step enter | Get in the car.\nstep reach 34.02 -118.5 8 | Finish.\n";

    #[test]
    fn a_course_of_places_is_taken_from_a_player() {
        let dash = Scenario::from_player(DASH).unwrap();
        assert_eq!(dash.author, "Ann");
        assert_eq!(dash.tried_s, Some(29.5));
        assert_eq!(dash.props[0].deck_m, Some(12.0));
    }

    #[test]
    fn what_acts_on_the_world_or_makes_no_sense_is_not() {
        let but = |from: &str, to: &str| {
            assert!(DASH.contains(from), "{from}");
            Scenario::from_player(&DASH.replace(from, to)).unwrap_err()
        };
        assert!(but("limit", "rule gravity 2\nlimit").contains("rules"));
        assert!(but("limit", "script\nfn f() {}\nend script\nlimit").contains("script"));
        assert!(but("limit 90\n", "").contains("time limit"));
        assert!(but("limit 90", "limit 90000").contains("time limit"));
        assert!(but("scenario dash", "scenario ../dash").contains("short name"));
        assert!(but("title Dash", &format!("title {}", "x".repeat(41))).contains("name"));
        assert!(but("start 34.01 -118.5 90\n", "").contains("begins"));
        assert!(but("34.02 -118.5 8", "36.02 -118.5 8").contains("too far"));
        assert!(but("34.02 -118.5 8", "34.02 -118.5 800").contains("fit size"));
        assert!(but("place car 34.01", "place car 34.2").contains("vehicles"));
        assert!(but("step enter", "step fly").contains("does not read"));
        let long = format!("{DASH}#{}", "x".repeat(MAX_SHARED_BYTES));
        assert!(Scenario::from_player(&long).is_err());
        let many = "step reach 34.02 -118.5 8 | On.\n".repeat(MAX_STEPS);
        assert!(Scenario::from_player(&format!("{DASH}{many}")).is_err());
    }

    #[test]
    fn a_course_is_the_same_whatever_its_times_are_worth() {
        let dash = Scenario::from_player(DASH).unwrap();
        let other = DASH.replace("gold 30", "gold 25").replace("Ann", "Bo");
        let other = Scenario::from_player(&other).unwrap();
        assert_eq!(dash.course(), other.course());
        let longer = Scenario::from_player(&DASH.replace("34.02", "34.03")).unwrap();
        assert_ne!(dash.course(), longer.course());
    }
}
