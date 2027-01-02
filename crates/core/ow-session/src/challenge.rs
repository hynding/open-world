//! Challenges and missions that players make, as they are asked for, shown and kept.
//!
//! A mission is shared, begun and taken down like a challenge, and is one of them wherever
//! this speaks of challenges.
//!
//! A player sends a server a [`ChallengeAsk`]: to begin a challenge of their
//! own, or one that is shared there, to leave it, or to share one with
//! whoever plays there. The server answers with [`ChallengeNews`]. What is
//! shared it keeps in a [`ChallengeList`], which can be written to a file.

use crate::lobby::{MAX_NAME_CHARS, begin, clean_name, open};
use ow_scenario::{Goal, MAX_SHARED_BYTES, MAX_TITLE_CHARS, PropKind, Scenario, distance_m};
use ow_wire::{ByteReader, ByteWriter, WireError};
use std::fmt;

/// The four bytes a [`ChallengeAsk`] begins with.
pub const CHALLENGE_ASK_MAGIC: [u8; 4] = *b"OWCA";
/// The four bytes [`ChallengeNews`] begins with.
pub const CHALLENGE_NEWS_MAGIC: [u8; 4] = *b"OWCN";
/// The most challenges that are shared on one server.
pub const MAX_SHARED: usize = 64;
/// The most that one player's device shares on one server.
pub const MAX_SHARED_EACH: usize = 8;
/// The longest thing the server says about them, in bytes.
const MAX_SAID_BYTES: usize = 300;
/// What a list of shared challenges begins with when written out.
const HEADING: &str = "# Challenges that players share. Each begins with its number, the number of its \
                       owner's device and their name.\n";
/// The line after the last of a challenge.
const END: &str = "end shared";

/// A text of at most so many bytes.
fn text(r: &mut ByteReader<'_>, most: usize) -> Result<String, WireError> {
    let text = r.string()?;
    if text.len() > most {
        return Err(WireError::BlockTooLarge(text.len() as u64));
    }
    Ok(text.to_owned())
}

/// What a player asks of a server about challenges.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChallengeAsk {
    /// To begin the challenge this scenario file holds.
    Begin(String),
    /// To begin the one shared under this number.
    BeginShared(u32),
    /// To leave the challenge they are in.
    Leave,
    /// To share the challenge this scenario file holds, in place of their earlier one of
    /// the same short name.
    Share(String),
    /// To stop sharing the one of this number.
    TakeDown(u32),
    /// For the scenario file of the one of this number.
    Copy(u32),
}

impl ChallengeAsk {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = begin(CHALLENGE_ASK_MAGIC);
        let mut numbered = |tag: u8, number: u32| {
            w.u8(tag);
            w.varint(u64::from(number));
        };
        match self {
            Self::BeginShared(number) => numbered(1, *number),
            Self::TakeDown(number) => numbered(4, *number),
            Self::Copy(number) => numbered(5, *number),
            Self::Begin(text) => {
                w.u8(0);
                w.string(text);
            }
            Self::Leave => w.u8(2),
            Self::Share(text) => {
                w.u8(3);
                w.string(text);
            }
        }
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed or too long.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = open(bytes, CHALLENGE_ASK_MAGIC)?;
        let number = |r: &mut ByteReader<'_>| Ok(r.varint()?.min(u64::from(u32::MAX)) as u32);
        Ok(match r.u8()? {
            0 => Self::Begin(text(&mut r, MAX_SHARED_BYTES)?),
            1 => Self::BeginShared(number(&mut r)?),
            2 => Self::Leave,
            3 => Self::Share(text(&mut r, MAX_SHARED_BYTES)?),
            4 => Self::TakeDown(number(&mut r)?),
            5 => Self::Copy(number(&mut r)?),
            tag => return Err(WireError::UnknownTag(tag)),
        })
    }
}

/// One shared challenge as a player is told of it.
#[derive(Debug, Clone, PartialEq)]
pub struct SharedChallenge {
    /// The number it is asked for by.
    pub number: u32,
    /// What it is called.
    pub title: String,
    /// The name of whoever shares it.
    pub by: String,
    /// Whether the player who is told may take it down.
    pub own: bool,
    /// How many places it leads to, without the start line; for a mission, how many scenes it
    /// has.
    pub places: u32,
    /// How many people a mission has.
    pub people: u32,
    /// How many ways a mission ends; 0 for what is none.
    pub endings: u32,
    /// How long it is from place to place, in metres.
    pub length_m: f32,
    /// The vehicle it puts out, if it does.
    pub vehicle: Option<PropKind>,
    /// The best time on this server, in seconds, and whose it is.
    pub best: Option<(f32, String)>,
}

/// What the server tells a player about challenges.
#[derive(Debug, Clone, PartialEq)]
pub enum ChallengeNews {
    /// All that are shared here now.
    Board(Vec<SharedChallenge>),
    /// The scenario file that was asked for.
    Copy(String),
    /// What came of something they asked for, in words.
    Said(String),
    /// They are on the mission of this short name, which a player made.
    MissionOn(String),
    /// They are on none any more.
    MissionOver {
        /// The short name of the ending they came to, if it was not broken off.
        ending: Option<String>,
        /// How long they were on it, in seconds.
        seconds: f32,
    },
}

impl ChallengeNews {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = begin(CHALLENGE_NEWS_MAGIC);
        match self {
            Self::Board(shared) => {
                w.u8(0);
                w.varint(shared.len() as u64);
                for one in shared {
                    one.write(&mut w);
                }
            }
            Self::Copy(text) => {
                w.u8(1);
                w.string(text);
            }
            Self::Said(words) => {
                w.u8(2);
                w.string(words);
            }
            Self::MissionOn(id) => {
                w.u8(3);
                w.string(id);
            }
            Self::MissionOver { ending, seconds } => {
                w.u8(4);
                w.bool(ending.is_some());
                if let Some(ending) = ending {
                    w.string(ending);
                }
                w.f32(*seconds);
            }
        }
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed or too long.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = open(bytes, CHALLENGE_NEWS_MAGIC)?;
        Ok(match r.u8()? {
            0 => {
                let count = r.varint()?;
                if count > MAX_SHARED as u64 {
                    return Err(WireError::BlockTooLarge(count));
                }
                let mut shared = Vec::new();
                for _ in 0..count {
                    shared.push(SharedChallenge::read(&mut r)?);
                }
                Self::Board(shared)
            }
            1 => Self::Copy(text(&mut r, MAX_SHARED_BYTES)?),
            2 => Self::Said(text(&mut r, MAX_SAID_BYTES)?),
            3 => Self::MissionOn(text(&mut r, MAX_SAID_BYTES)?),
            4 => Self::MissionOver {
                ending: if r.bool()? {
                    Some(text(&mut r, MAX_SAID_BYTES)?)
                } else {
                    None
                },
                seconds: Some(r.f32()?).filter(|s| s.is_finite()).unwrap_or(0.0),
            },
            tag => return Err(WireError::UnknownTag(tag)),
        })
    }
}

impl SharedChallenge {
    fn write(&self, w: &mut ByteWriter) {
        w.varint(u64::from(self.number));
        w.string(&self.title);
        w.string(&self.by);
        w.bool(self.own);
        for count in [self.places, self.people, self.endings] {
            w.varint(u64::from(count));
        }
        w.f32(self.length_m);
        let vehicle = PropKind::ALL
            .iter()
            .position(|kind| Some(*kind) == self.vehicle);
        w.u8(vehicle.map_or(0, |place| place as u8 + 1));
        w.bool(self.best.is_some());
        if let Some((seconds, name)) = &self.best {
            w.f32(*seconds);
            w.string(name);
        }
    }

    fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        // A letter takes at most four bytes.
        const TITLE_BYTES: usize = MAX_TITLE_CHARS * 4;
        const NAME_BYTES: usize = MAX_NAME_CHARS * 4;
        let real = |v: f32| if v.is_finite() { v.max(0.0) } else { 0.0 };
        let count = |r: &mut ByteReader<'_>| Ok(r.varint()?.min(u64::from(u32::MAX)) as u32);
        Ok(Self {
            number: count(r)?,
            title: text(r, TITLE_BYTES)?,
            by: text(r, NAME_BYTES)?,
            own: r.bool()?,
            places: count(r)?,
            people: count(r)?,
            endings: count(r)?,
            length_m: real(r.f32()?),
            vehicle: match r.u8()? {
                0 => None,
                place => Some(
                    *PropKind::ALL
                        .get(usize::from(place) - 1)
                        .ok_or(WireError::UnknownTag(place))?,
                ),
            },
            best: if r.bool()? {
                Some((real(r.f32()?), text(r, NAME_BYTES)?))
            } else {
                None
            },
        })
    }
}

/// The best time of a shared challenge.
#[derive(Debug, Clone, PartialEq)]
struct Best {
    seconds: f32,
    /// A digest of the course and the rules it was set by.
    course: u32,
    name: String,
}

/// A challenge that a player shares.
#[derive(Debug, Clone, PartialEq)]
struct Shared {
    number: u32,
    /// The number of the owner's device.
    token: u64,
    owner: String,
    scenario: Scenario,
    best: Option<Best>,
}

/// Every challenge that is shared on a server, as a list that can be kept in a file.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChallengeList {
    shared: Vec<Shared>,
}

/// A line of a list of challenges that does not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChallengeListError {
    /// The line's number, from 1; for a challenge that does not read, that of its first.
    pub line: usize,
    /// What is wrong.
    pub problem: String,
}

impl fmt::Display for ChallengeListError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.problem)
    }
}

impl std::error::Error for ChallengeListError {}

/// Reads `NUMBER DEVICE NAME`.
fn owner_of(rest: &str) -> Option<(u32, u64, String)> {
    let (number, rest) = rest.split_once(' ')?;
    let (token, name) = rest.split_once(' ')?;
    let token = u64::from_str_radix(token, 16).ok().filter(|t| *t != 0)?;
    Some((number.parse().ok()?, token, clean_name(name)?))
}

/// Reads `SECONDS COURSE NAME`.
fn best_of(rest: &str) -> Option<Best> {
    let (seconds, rest) = rest.split_once(' ')?;
    let (course, name) = rest.split_once(' ')?;
    let seconds: f32 = seconds.parse().ok()?;
    Some(Best {
        seconds: Some(seconds).filter(|s| s.is_finite() && *s > 0.0)?,
        course: u32::from_str_radix(course, 16).ok()?,
        name: clean_name(name)?,
    })
}

impl ChallengeList {
    /// Reads a list written by [`ChallengeList::to_text`].
    pub fn parse(text: &str) -> Result<Self, ChallengeListError> {
        let mut list = Self::default();
        let mut lines = text.lines().enumerate();
        while let Some((index, line)) = lines.next() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let fail = |problem: &str| ChallengeListError {
                line: index + 1,
                problem: problem.to_owned(),
            };
            let (number, token, owner) = line
                .strip_prefix("shared ")
                .and_then(owner_of)
                .ok_or_else(|| fail("expected \"shared\", a number, a device number and a name"))?;
            if list.find(number).is_some() {
                return Err(fail("the number is another challenge's"));
            }
            let mut best = None;
            let mut scenario = String::new();
            loop {
                let Some((_, line)) = lines.next() else {
                    return Err(fail("the challenge has no \"end shared\""));
                };
                if line.trim() == END {
                    break;
                }
                match line.strip_prefix("best ") {
                    Some(rest) => {
                        best = Some(best_of(rest).ok_or_else(|| fail("its best time is wrong"))?);
                    }
                    None => {
                        scenario.push_str(line);
                        scenario.push('\n');
                    }
                }
            }
            let scenario = Scenario::from_player(&scenario).map_err(|problem| fail(&problem))?;
            list.shared.push(Shared {
                number,
                token,
                owner,
                scenario,
                best,
            });
        }
        Ok(list)
    }

    /// The list as text.
    pub fn to_text(&self) -> String {
        let mut text = HEADING.to_owned();
        for shared in &self.shared {
            text.push_str(&format!(
                "\nshared {} {:016x} {}\n",
                shared.number, shared.token, shared.owner
            ));
            if let Some(best) = &shared.best {
                text.push_str(&format!(
                    "best {} {:08x} {}\n",
                    best.seconds, best.course, best.name
                ));
            }
            text.push_str(&shared.scenario.to_text());
            text.push_str(&format!("{END}\n"));
        }
        text
    }

    fn find(&self, number: u32) -> Option<&Shared> {
        self.shared.iter().find(|shared| shared.number == number)
    }

    /// The challenge of a number.
    pub fn scenario(&self, number: u32) -> Option<&Scenario> {
        self.find(number).map(|shared| &shared.scenario)
    }

    /// How many are shared.
    pub fn len(&self) -> usize {
        self.shared.len()
    }

    /// Whether none are.
    pub fn is_empty(&self) -> bool {
        self.shared.is_empty()
    }

    /// Shares a challenge of whoever holds the device of a number, in place of their earlier
    /// one of the same short name. Returns the number it goes by, or why it is not shared, in
    /// words for them.
    pub fn share(
        &mut self,
        token: u64,
        owner: &str,
        scenario: Scenario,
    ) -> Result<u32, &'static str> {
        if token == 0 {
            return Err("Sharing needs a device this server can tell from others");
        }
        let earlier = self
            .shared
            .iter_mut()
            .find(|shared| shared.token == token && shared.scenario.id == scenario.id);
        if let Some(earlier) = earlier {
            if earlier.scenario.course() != scenario.course() {
                earlier.best = None;
            }
            owner.clone_into(&mut earlier.owner);
            earlier.scenario = scenario;
            return Ok(earlier.number);
        }
        if self.shared.len() >= MAX_SHARED {
            return Err("This server holds as many shared challenges as it can");
        }
        let own = self.shared.iter().filter(|shared| shared.token == token);
        if own.count() >= MAX_SHARED_EACH {
            return Err("You share as many challenges here as you can: take one down first");
        }
        let last = self.shared.iter().map(|shared| shared.number).max();
        let number = last.unwrap_or(0).saturating_add(1);
        self.shared.push(Shared {
            number,
            token,
            owner: owner.to_owned(),
            scenario,
            best: None,
        });
        Ok(number)
    }

    /// Whether whoever holds a device may take a challenge down: its owner may, and a
    /// moderator any.
    fn may_take_down(shared: &Shared, token: u64, moderates: bool) -> bool {
        moderates || token != 0 && shared.token == token
    }

    /// Takes a challenge down for the holder of a device. Returns what it was called, or why
    /// it still stands, in words for them.
    pub fn take_down(
        &mut self,
        number: u32,
        token: u64,
        moderates: bool,
    ) -> Result<String, &'static str> {
        let Some(shared) = self.find(number) else {
            return Err("That challenge is not shared here any more");
        };
        if !Self::may_take_down(shared, token, moderates) {
            return Err("Only whoever shares a challenge can take it down");
        }
        let title = shared.scenario.title.clone();
        self.shared.retain(|shared| shared.number != number);
        Ok(title)
    }

    /// Notes that someone finished a challenge in so many seconds, by the course and rules of
    /// a digest. Returns whether that is the best time so far.
    pub fn finished(&mut self, number: u32, course: u32, seconds: f32, name: &str) -> bool {
        let shared = self
            .shared
            .iter_mut()
            .find(|shared| shared.number == number);
        let Some(shared) = shared.filter(|_| seconds.is_finite() && seconds > 0.0) else {
            return false;
        };
        // A time by other rules is no time to beat.
        let is_best = shared
            .best
            .as_ref()
            .is_none_or(|best| best.course != course || seconds < best.seconds);
        if is_best {
            shared.best = Some(Best {
                seconds,
                course,
                name: name.to_owned(),
            });
        }
        is_best
    }

    /// What the holder of a device is told of all that is shared.
    pub fn board(&self, token: u64, moderates: bool) -> Vec<SharedChallenge> {
        let row = |shared: &Shared| {
            let places: Vec<(f64, f64)> = shared
                .scenario
                .steps
                .iter()
                .filter_map(|step| match step.goal {
                    Goal::Reach {
                        latitude_deg,
                        longitude_deg,
                        ..
                    } => Some((latitude_deg, longitude_deg)),
                    _ => None,
                })
                .collect();
            let length_m: f64 = places
                .windows(2)
                .map(|pair| distance_m(pair[0], pair[1]))
                .sum();
            let scenario = &shared.scenario;
            let places = if scenario.is_mission() {
                scenario.steps.len()
            } else {
                places.len().saturating_sub(1)
            };
            SharedChallenge {
                number: shared.number,
                title: shared.scenario.title.clone(),
                by: shared.owner.clone(),
                own: Self::may_take_down(shared, token, moderates),
                places: places as u32,
                people: scenario.plot.cast.len() as u32,
                endings: scenario.plot.endings.len() as u32,
                length_m: length_m as f32,
                vehicle: shared.scenario.props.first().map(|prop| prop.kind),
                best: shared
                    .best
                    .as_ref()
                    .map(|best| (best.seconds, best.name.clone())),
            }
        };
        self.shared.iter().map(row).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MessageKind, message_kind};

    fn dash(id: &str) -> Scenario {
        let text = format!(
            "scenario {id}\ntitle Dash {id}\nstart 34.01 -118.5 90\nlimit 90\n\
             place bicycle 34.01 -118.5 90\nstep reach 34.01 -118.5 5 | Start.\n\
             step reach 34.011 -118.5 8 | On.\nstep reach 34.01 -118.5 8 | Finish.\n"
        );
        Scenario::from_player(&text).unwrap()
    }

    #[test]
    fn asks_round_trip() {
        for ask in [
            ChallengeAsk::Begin("scenario a".to_owned()),
            ChallengeAsk::BeginShared(3),
            ChallengeAsk::Leave,
            ChallengeAsk::Share("scenario b".to_owned()),
            ChallengeAsk::TakeDown(300),
            ChallengeAsk::Copy(1),
        ] {
            let bytes = ask.encode();
            assert_eq!(message_kind(&bytes), Some(MessageKind::ChallengeAsk));
            assert_eq!(ChallengeAsk::decode(&bytes), Ok(ask));
        }
        let long = ChallengeAsk::Begin("x".repeat(MAX_SHARED_BYTES + 1));
        assert!(ChallengeAsk::decode(&long.encode()).is_err());
    }

    #[test]
    fn news_round_trips() {
        let mut list = ChallengeList::default();
        let number = list.share(7, "Ann", dash("a")).unwrap();
        list.share(8, "Bo", dash("b")).unwrap();
        assert!(list.finished(number, 5, 31.5, "Cy"));
        for news in [
            ChallengeNews::Board(list.board(7, false)),
            ChallengeNews::Copy("scenario a".to_owned()),
            ChallengeNews::Said("Shared.".to_owned()),
            ChallengeNews::MissionOn("parcel".to_owned()),
            ChallengeNews::MissionOver {
                ending: None,
                seconds: 3.5,
            },
            ChallengeNews::MissionOver {
                ending: Some("kind".to_owned()),
                seconds: 90.0,
            },
        ] {
            let bytes = news.encode();
            assert_eq!(message_kind(&bytes), Some(MessageKind::ChallengeNews));
            assert_eq!(ChallengeNews::decode(&bytes), Ok(news.clone()));
            for short in 0..bytes.len() {
                assert!(ChallengeNews::decode(&bytes[..short]).is_err());
            }
        }
    }

    #[test]
    fn a_list_reads_back_as_it_was_written() {
        let mut list = ChallengeList::default();
        assert_eq!(list.share(7, "Ann Lee", dash("a")), Ok(1));
        assert_eq!(list.share(8, "Bo", dash("a")), Ok(2));
        list.finished(2, 0xbeef, 31.25, "Ann Lee");
        assert_eq!(ChallengeList::parse(&list.to_text()), Ok(list.clone()));
        let text = list.to_text();
        for (from, to, line) in [
            ("shared 1 0000000000000007 Ann Lee", "shared 1 Ann", 3),
            ("shared 1 0000000000000007", "shared 1 0", 3),
            ("shared 2", "shared 1", 14),
            ("best 31.25", "best none", 14),
            ("end shared", "", 3),
            ("limit 90", "limit 90\nrule a 2", 3),
        ] {
            assert!(text.contains(from), "{from}");
            let error = ChallengeList::parse(&text.replace(from, to)).unwrap_err();
            assert_eq!(error.line, line, "{from}: {error}");
        }
    }

    #[test]
    fn the_board_says_what_there_is_and_whose() {
        let mut list = ChallengeList::default();
        list.share(7, "Ann", dash("a")).unwrap();
        list.share(8, "Bo", dash("b")).unwrap();
        let board = list.board(8, false);
        assert_eq!((board[0].own, board[1].own), (false, true));
        assert_eq!(board[0].places, 2);
        assert!((board[0].length_m - 222.4).abs() < 0.5);
        assert_eq!(board[0].vehicle, Some(PropKind::Bicycle));
        assert!(list.board(9, true).iter().all(|row| row.own));
        assert!(list.board(0, false).iter().all(|row| !row.own));
    }

    #[test]
    fn a_mission_is_shared_like_a_challenge() {
        let text = "scenario parcel\ntitle The parcel\nstart 34 -118 0\n\
                    cast ann 34 -118 0 | Ann\nend kind | Thank you.\n\
                    step talk ann | Talk to Ann.\nsay Hello.\nanswer Hello.\n\
                    step wait 5 | Wait.\nthen kind\n";
        let mut list = ChallengeList::default();
        list.share(7, "Ann", Scenario::from_player(text).unwrap())
            .unwrap();
        let row = list.board(7, false).remove(0);
        assert_eq!((row.places, row.people, row.endings), (2, 1, 1));
        assert_eq!(ChallengeList::parse(&list.to_text()), Ok(list));
    }

    #[test]
    fn a_challenge_is_replaced_and_taken_down_by_its_owner_alone() {
        let mut list = ChallengeList::default();
        assert!(list.share(0, "Nobody", dash("a")).is_err());
        assert_eq!(list.share(7, "Ann", dash("a")), Ok(1));
        assert!(list.finished(1, 5, 20.0, "Bo"));
        // Times worth something else leave the best time standing; another course does not.
        let mut other = dash("a");
        other.timing.limit_s = Some(120.0);
        assert_eq!(list.share(7, "Ann", other.clone()), Ok(1));
        assert!(list.board(7, false)[0].best.is_some());
        other.steps.pop();
        assert_eq!(list.share(7, "Ann", other), Ok(1));
        assert!(list.board(7, false)[0].best.is_none());
        assert!(list.take_down(1, 8, false).is_err());
        assert!(list.take_down(1, 0, false).is_err());
        assert_eq!(list.take_down(1, 7, false), Ok("Dash a".to_owned()));
        assert!(list.take_down(1, 7, false).is_err());
        list.share(7, "Ann", dash("a")).unwrap();
        assert!(list.take_down(1, 9, true).is_ok() && list.is_empty());
    }

    #[test]
    fn no_player_fills_a_server() {
        let mut list = ChallengeList::default();
        for number in 0..MAX_SHARED_EACH {
            list.share(7, "Ann", dash(&format!("a{number}"))).unwrap();
        }
        assert!(list.share(7, "Ann", dash("b")).is_err());
        assert!(list.share(7, "Ann", dash("a0")).is_ok());
        for number in MAX_SHARED_EACH..MAX_SHARED {
            let token = 100 + number as u64;
            list.share(token, "Bo", dash("b")).unwrap();
        }
        assert!(list.share(9, "Cy", dash("b")).is_err());
        assert_eq!(list.len(), MAX_SHARED);
    }

    #[test]
    fn the_best_time_is_the_shortest_by_the_same_rules() {
        let mut list = ChallengeList::default();
        list.share(7, "Ann", dash("a")).unwrap();
        assert!(list.finished(1, 5, 30.0, "Bo"));
        assert!(!list.finished(1, 5, 31.0, "Cy"));
        assert!(!list.finished(1, 5, 0.0, "Cy"));
        assert!(list.finished(1, 5, 29.0, "Cy"));
        assert!(list.finished(1, 6, 40.0, "Di"));
        assert!(!list.finished(2, 6, 1.0, "Di"));
        let best = list.board(0, false)[0].best.clone();
        assert_eq!(best, Some((40.0, "Di".to_owned())));
    }
}
