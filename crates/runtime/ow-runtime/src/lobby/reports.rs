//! Telling whoever keeps order of another player.
//!
//! A player says `/report NAME REASON`. What is kept of it is who told of whom and why, where
//! they were, and the last things they said that the one who told could hear. Moderators who are
//! here are told at once, see what is open with `/reports`, and put one away with `/settle`.

use super::door::Door;
use super::{Lobby, MODERATORS_ONLY};
use crate::Eyes;
use ow_geo::Geodetic;
use ow_port_net::PeerId;
use ow_port_telemetry::Severity;
use ow_session::{Named, Report, ReportList, WORDS_KEPT};
use std::collections::{BTreeMap, VecDeque};

/// For how long somebody who has left can still be told of, in seconds.
const LEFT_WITHIN_S: f64 = 900.0;
/// The most players who have left that are kept for that.
const LEFT_MOST: usize = 200;
/// How many reports one player can make in [`WINDOW_S`].
const EACH_MOST: usize = 5;
/// The span over which reports are counted, in seconds.
const WINDOW_S: f64 = 600.0;
/// How many reports are told at a time, newest last.
const TOLD_MOST: usize = 8;
/// What `/report` needs.
const HOW: &str = "Say /report, a NAME and what they did.";

/// What players have told of each other, as a resource of the server's world. The host puts in
/// what it has kept from before, and keeps what it finds changed.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Reports(pub ReportList);

/// What a clock on the wall says, as a resource of the server's world that the host renews: in
/// seconds since the start of 1970. Only what is kept for people to read is dated by it, and
/// nothing in the world goes by it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WallClock(pub u64);

/// Somebody who spoke here or was here a moment ago.
#[derive(Debug, Clone, Default)]
struct Known {
    token: u64,
    /// What they said last, oldest first, and who it was meant for: their group or everybody.
    words: VecDeque<(String, bool)>,
    /// When they left and where they were then, in Earth-centred metres, if they are gone.
    left: Option<(f64, Option<ow_math::DVec3>)>,
}

/// What the door remembers for reports.
#[derive(Debug, Default)]
pub(super) struct Memory {
    /// By name.
    known: BTreeMap<String, Known>,
    /// When each player made reports, in seconds, and of whom.
    made: BTreeMap<PeerId, VecDeque<(f64, String)>>,
}

impl Memory {
    /// Notes what somebody said.
    pub(super) fn said(&mut self, name: &str, token: u64, text: &str, to_group: bool) {
        let known = self.known.entry(name.to_owned()).or_default();
        if known.token != token || known.left.is_some() {
            // Another player who has taken the name.
            *known = Known {
                token,
                ..Known::default()
            };
        }
        known.words.push_back((text.to_owned(), to_group));
        if known.words.len() > WORDS_KEPT {
            known.words.pop_front();
        }
    }

    /// Notes that somebody has left.
    pub(super) fn left(
        &mut self,
        peer: PeerId,
        name: &str,
        token: u64,
        at: Option<ow_math::DVec3>,
        seconds: f64,
    ) {
        self.made.remove(&peer);
        let known = self.known.entry(name.to_owned()).or_default();
        known.token = token;
        known.left = Some((seconds, at));
        self.known.retain(|_, known| {
            known
                .left
                .is_none_or(|(at_s, _)| seconds - at_s <= LEFT_WITHIN_S)
        });
        while self.known.len() > LEFT_MOST {
            let oldest = self
                .known
                .iter()
                .filter_map(|(name, known)| Some((known.left?.0, name.clone())))
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, name)) = oldest else { break };
            self.known.remove(&name);
        }
    }

    /// Whether a player may make another report now, of somebody, or what they are told.
    fn may_tell(&mut self, by: PeerId, of: &str, seconds: f64) -> Result<(), &'static str> {
        let made = self.made.entry(by).or_default();
        made.retain(|(at_s, _)| seconds - at_s <= WINDOW_S);
        if made.iter().any(|(_, name)| name == of) {
            return Err("You have reported them already. Thank you.");
        }
        if made.len() >= EACH_MOST {
            return Err("You have made many reports. Wait a while with the next.");
        }
        made.push_back((seconds, of.to_owned()));
        Ok(())
    }
}

/// The name among `names` with which a line begins, typed in whatever letters, and what comes
/// after it. Of several it is the longest.
fn named<'a>(
    line: &'a str,
    names: impl Iterator<Item = &'a String>,
) -> Option<(&'a String, &'a str)> {
    let begins = |name: &&String| {
        let mut rest = line.chars();
        let mut letters = name.chars();
        let is_same = letters.all(|letter| {
            rest.next()
                .is_some_and(|typed| typed.to_lowercase().eq(letter.to_lowercase()))
        });
        let rest = rest.as_str();
        (is_same && (rest.is_empty() || rest.starts_with(' '))).then_some(rest)
    };
    names
        .filter_map(|name| Some((name, begins(&name)?)))
        .max_by_key(|(name, _)| name.len())
        .map(|(name, rest)| (name, rest.trim()))
}

fn in_degrees(at: Option<ow_math::DVec3>) -> (f64, f64) {
    at.map(Geodetic::from_ecef)
        .map_or((0.0, 0.0), |at| (at.latitude_deg(), at.longitude_deg()))
}

impl Lobby {
    /// Does what a line about reports asks for, and returns the answer. Nothing when it is not
    /// about them.
    pub(super) fn hear_of_reports(
        &mut self,
        door: &mut Door<'_>,
        from: PeerId,
        line: &str,
    ) -> Option<String> {
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        let rest = rest.trim();
        let word = word.to_lowercase();
        if word == "report" {
            return Some(self.report(door, from, rest));
        }
        if word != "reports" && word != "settle" {
            return None;
        }
        let token = door.members.of(from).map_or(0, |member| member.token);
        if !door.moderators.holds(token) {
            return Some(MODERATORS_ONLY.to_owned());
        }
        if word == "settle" {
            return Some(door.settle(rest));
        }
        let told = door.open_reports();
        let (last, others) = told.split_last()?;
        for line in others {
            door.say(from, line.clone());
        }
        Some(last.clone())
    }

    /// One player tells of another.
    fn report(&mut self, door: &mut Door<'_>, from: PeerId, line: &str) -> String {
        let Some(teller) = door.members.of(from).cloned() else {
            return String::new();
        };
        let here: Vec<(PeerId, String, u64)> = door
            .members
            .iter()
            .map(|(peer, member)| (peer, member.name.clone(), member.token))
            .collect();
        let names = here.iter().map(|(_, name, _)| name);
        let gone = self.reports.known.iter();
        let gone = gone.filter(|(_, known)| known.left.is_some());
        let names: Vec<String> = names.chain(gone.map(|(name, _)| name)).cloned().collect();
        let Some((name, reason)) = named(line, names.iter()) else {
            return if line.is_empty() {
                HOW.to_owned()
            } else {
                format!("Nobody here is called that. {HOW}")
            };
        };
        if *name == teller.name {
            return "That is you.".to_owned();
        }
        if reason.is_empty() {
            return HOW.to_owned();
        }
        if let Err(words) = self.reports.may_tell(from, name, door.seconds) {
            return words.to_owned();
        }
        let eyes = door.world.resource::<Eyes>();
        let found = here.iter().find(|(_, other, _)| other == name);
        let known = self.reports.known.get(name);
        let (token, at, is_together) = match found {
            Some((peer, _, token)) => (
                *token,
                eyes.and_then(|eyes| eyes.of(*peer)),
                door.groups.are_together(from, *peer),
            ),
            None => (
                known.map_or(0, |known| known.token),
                known.and_then(|known| known.left?.1),
                false,
            ),
        };
        let words = known
            .filter(|known| known.token == token)
            .into_iter()
            .flat_map(|known| &known.words)
            .filter(|(_, to_group)| !to_group || is_together)
            .map(|(said, _)| said.clone())
            .collect();
        let mut report = Report {
            number: 0,
            is_settled: false,
            at_unix_s: door.world.resource::<WallClock>().map_or(0, |now| now.0),
            by: Named {
                token: teller.token,
                name: teller.name,
            },
            of: Named {
                token,
                name: name.clone(),
            },
            at_deg: in_degrees(at),
            reason: reason.to_owned(),
            words,
        };
        report.number = door.reports.add(report.clone());
        door.log(Severity::Warning, &format!("report {report}"));
        let moderators: Vec<PeerId> = door
            .members
            .iter()
            .filter(|(peer, member)| *peer != from && door.moderators.holds(member.token))
            .filter(|(_, member)| member.name != *name)
            .map(|(peer, _)| peer)
            .collect();
        for peer in moderators {
            door.say(peer, format!("Report {report}"));
        }
        format!("Thank you. Whoever keeps order here is told of {name}.")
    }
}

impl Door<'_> {
    /// Marks the report with this number as dealt with, and says so.
    pub(super) fn settle(&mut self, number: &str) -> String {
        let found = number.trim().trim_start_matches('#').parse();
        if found.is_ok_and(|number| self.reports.settle(number)) {
            format!("Report {} is settled.", number.trim())
        } else {
            "There is no open report with that number.".to_owned()
        }
    }

    /// The reports nobody has dealt with, in words, newest last.
    pub(super) fn open_reports(&self) -> Vec<String> {
        let open: Vec<String> = self.reports.open().map(Report::to_string).collect();
        let Some(more) = open.len().checked_sub(TOLD_MOST).filter(|more| *more > 0) else {
            return if open.is_empty() {
                vec!["No report is open.".to_owned()]
            } else {
                open
            };
        };
        let mut told = vec![format!("{more} older reports are open besides these.")];
        told.extend(open.into_iter().skip(more));
        told
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_with_spaces_is_told_from_the_reason() {
        let names: Vec<String> = ["Bo", "Bo the Loud", "Zoë"].map(str::to_owned).to_vec();
        let found = |line| named(line, names.iter()).map(|(name, rest)| (name.as_str(), rest));
        assert_eq!(
            found("bo the loud throws stones"),
            Some(("Bo the Loud", "throws stones"))
        );
        assert_eq!(found("Bo is rude"), Some(("Bo", "is rude")));
        assert_eq!(found("ZOË"), Some(("Zoë", "")));
        assert_eq!(found("Bob is rude"), None);
    }

    #[test]
    fn nobody_is_reported_twice_at_once_and_nobody_reports_without_end() {
        let mut memory = Memory::default();
        let by = PeerId(1);
        assert!(memory.may_tell(by, "Bo", 0.0).is_ok());
        assert!(memory.may_tell(by, "Bo", 60.0).is_err());
        for number in 1..EACH_MOST {
            assert!(memory.may_tell(by, &number.to_string(), 70.0).is_ok());
        }
        assert!(memory.may_tell(by, "Cy", 80.0).is_err());
        assert!(memory.may_tell(PeerId(2), "Bo", 80.0).is_ok());
        assert!(memory.may_tell(by, "Bo", WINDOW_S + 80.0).is_ok());
    }

    #[test]
    fn what_was_said_is_forgotten_with_who_said_it() {
        let mut memory = Memory::default();
        for number in 0..8 {
            memory.said("Bo", 7, &number.to_string(), false);
        }
        let words = |memory: &Memory| memory.known.get("Bo").map(|known| known.words.len());
        assert_eq!(words(&memory), Some(WORDS_KEPT));
        memory.left(PeerId(1), "Bo", 7, None, 10.0);
        memory.left(PeerId(2), "Cy", 8, None, 20.0);
        assert_eq!(words(&memory), Some(WORDS_KEPT));
        memory.said("Bo", 9, "I am another", false);
        assert_eq!(words(&memory), Some(1));
        memory.left(PeerId(3), "Di", 9, None, 30.0 + LEFT_WITHIN_S);
        assert!(!memory.known.contains_key("Cy"));
    }
}
