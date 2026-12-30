//! What of a scenario a server takes from a player.
//!
//! A challenge a player made is run by a server they may not own, and shown
//! to people they do not know. So it holds places, a vehicle and times, and
//! nothing that acts on the world: no script and no rules.

use crate::{Goal, Scenario, distance_m};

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

impl Scenario {
    /// Reads a challenge that a player made, or says in words for that
    /// player why it is not taken: anything but a timed course of places,
    /// with a vehicle or without, is refused.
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
        if self.is_mission() {
            return Some("A mission cannot be shared as a challenge");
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
