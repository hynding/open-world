//! Places that players build and put up in a world while it runs.
//!
//! A place is a mod that holds nothing but models, things and people
//! ([`ow_mods::Mod::is_only_a_place`]). Whoever plays on a server sends it one with a
//! [`PlaceAsk`]; the server keeps those that stand in a [`PlaceList`], which can be written to
//! a file, and shows them to everybody with [`crate::Modded`].

use crate::lobby::{begin, clean_name, open};
use ow_mods::{MOST_PEOPLE, MOST_STANDING, Mod};
use ow_wire::{ByteReader, WireError};
use std::fmt;

/// The four bytes a [`PlaceAsk`] begins with.
pub const PLACE_ASK_MAGIC: [u8; 4] = *b"OWPA";
/// The most places that stand in one world at a time, besides those of its mods.
pub const MOST_PUT_UP: usize = 8;
/// The most people in all of them together.
const MOST_PEOPLE_UP: usize = 2 * MOST_PEOPLE;
/// The longest place that is put up, as text, in bytes.
pub const MOST_PUT_BYTES: usize = 72 * 1024;
/// What a list of places begins with when written out.
const HEADING: &str = "# Places that players put up. Each begins with its number, the number of its \
                       owner's device and their name.\n";
/// The line after the last of a place.
const END: &str = "end place up";

/// What a player asks of a server about places.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlaceAsk {
    /// To put up the place this mod holds, instead of their earlier one of the same
    /// identifier.
    Put(String),
    /// To take down the one of this number.
    TakeDown(u32),
}

impl PlaceAsk {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = begin(PLACE_ASK_MAGIC);
        match self {
            Self::Put(text) => {
                w.u8(0);
                w.string(text);
            }
            Self::TakeDown(number) => {
                w.u8(1);
                w.varint(u64::from(*number));
            }
        }
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed or too long.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r: ByteReader<'_> = open(bytes, PLACE_ASK_MAGIC)?;
        Ok(match r.u8()? {
            0 => {
                let text = r.string()?;
                if text.len() > MOST_PUT_BYTES {
                    return Err(WireError::BlockTooLarge(text.len() as u64));
                }
                Self::Put(text.to_owned())
            }
            1 => Self::TakeDown(r.varint()?.min(u64::from(u32::MAX)) as u32),
            tag => return Err(WireError::UnknownTag(tag)),
        })
    }
}

/// A place that stands in a world.
#[derive(Debug, Clone, PartialEq)]
pub struct StandingPlace {
    /// The number it is asked for by, from 1. One that is free is given out again.
    pub number: u32,
    /// The number of the owner's device.
    pub token: u64,
    /// The name of whoever put it up.
    pub owner: String,
    /// The place.
    pub place: Mod,
}

/// Every place that players have put up in a world.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PlaceList {
    up: Vec<StandingPlace>,
    /// How often it has changed.
    changes: u64,
}

/// A line of a list of places that does not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceListError {
    /// The line's number, from 1; for a place that does not read, that of its first.
    pub line: usize,
    /// What is wrong.
    pub problem: String,
}

impl fmt::Display for PlaceListError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.problem)
    }
}

impl std::error::Error for PlaceListError {}

/// Reads `NUMBER DEVICE NAME`.
fn owner_of(rest: &str) -> Option<(u32, u64, String)> {
    let mut parts = rest.splitn(3, ' ');
    let number = parts.next()?.parse().ok()?;
    let token = u64::from_str_radix(parts.next()?, 16).ok()?;
    let fits = (1..=MOST_PUT_UP as u32).contains(&number);
    fits.then_some((number, token, clean_name(parts.next()?)?))
}

/// Reads a mod that is to be put up while a world runs. Fails, in words for whoever sent it,
/// for one that does not read or holds more than a place. Its text is left without remarks.
pub fn place_from(text: &str) -> Result<Mod, String> {
    let mut place = Mod::parse(text).map_err(|error| error.to_string())?;
    if !place.is_only_a_place() {
        return Err("That mod holds more than a place: start the game with it instead".to_owned());
    }
    place.text = text_of(&place);
    Ok(place)
}

impl PlaceList {
    /// Reads a list written by [`PlaceList::to_text`].
    pub fn parse(text: &str) -> Result<Self, PlaceListError> {
        let mut list = Self::default();
        let mut lines = text.lines().enumerate();
        while let Some((index, line)) = lines.next() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let fail = |problem: &str| PlaceListError {
                line: index + 1,
                problem: problem.to_owned(),
            };
            let (number, token, owner) = line
                .strip_prefix("place up ")
                .and_then(owner_of)
                .ok_or_else(|| {
                    fail("expected \"place up\", a number, a device number and a name")
                })?;
            if list.of(number).is_some() {
                return Err(fail("the number is another place's"));
            }
            let mut text = String::new();
            loop {
                let Some((_, line)) = lines.next() else {
                    return Err(fail("the place has no \"end place up\""));
                };
                if line.trim() == END {
                    break;
                }
                text.push_str(line);
                text.push('\n');
            }
            let place = place_from(&text).map_err(|problem| fail(&problem))?;
            list.fits(&place, None).map_err(fail)?;
            list.up.push(StandingPlace {
                number,
                token,
                owner,
                place,
            });
        }
        list.changes = u64::from(!list.up.is_empty());
        Ok(list)
    }

    /// The list as text.
    pub fn to_text(&self) -> String {
        let mut text = HEADING.to_owned();
        for it in &self.up {
            text.push_str(&format!(
                "\nplace up {} {:016x} {}\n{}{END}\n",
                it.number, it.token, it.owner, it.place.text
            ));
        }
        text
    }

    /// The places that stand, in the order they were put up.
    pub fn iter(&self) -> impl Iterator<Item = &StandingPlace> {
        self.up.iter()
    }

    /// The place of a number.
    pub fn of(&self, number: u32) -> Option<&StandingPlace> {
        self.up.iter().find(|it| it.number == number)
    }

    /// How often the list has changed since it was made.
    pub fn changes(&self) -> u64 {
        self.changes
    }

    /// How many stand.
    pub fn len(&self) -> usize {
        self.up.len()
    }

    /// Whether none do.
    pub fn is_empty(&self) -> bool {
        self.up.is_empty()
    }

    /// Whether a place can stand beside the others, without the one of a number that it
    /// comes instead of.
    fn fits(&self, place: &Mod, instead_of: Option<u32>) -> Result<(), &'static str> {
        let others = || self.up.iter().filter(|it| Some(it.number) != instead_of);
        if others().count() >= MOST_PUT_UP {
            return Err("There are as many places up here as there can be");
        }
        let pieces: usize = others().map(|it| it.place.things.standing()).sum();
        let people: usize = others().map(|it| it.place.things.people.len()).sum();
        if pieces + place.things.standing() > MOST_STANDING
            || people + place.things.people.len() > MOST_PEOPLE_UP
        {
            return Err("With the other places up here that would be too much");
        }
        Ok(())
    }

    /// Puts up a place of whoever holds the device of a number, instead of their earlier one
    /// of the same identifier. They may have `most` up. Returns the number it goes by, or why
    /// it does not stand, in words for them.
    pub fn put(
        &mut self,
        token: u64,
        owner: &str,
        place: Mod,
        most: usize,
    ) -> Result<u32, &'static str> {
        let earlier = (self.up.iter())
            .position(|it| it.token == token && it.place.id == place.id)
            .and_then(|at| self.up.get(at).map(|it| (at, it.number)));
        self.fits(&place, earlier.map(|(_, number)| number))?;
        if let Some((at, number)) = earlier {
            if let Some(it) = self.up.get_mut(at)
                && (it.place != place || it.owner != owner)
            {
                owner.clone_into(&mut it.owner);
                it.place = place;
                self.changes += 1;
            }
            return Ok(number);
        }
        if self.up.iter().filter(|it| it.token == token).count() >= most {
            return Err("You have as many places up here as you can: take one down first");
        }
        let number = (1..=MOST_PUT_UP as u32)
            .find(|number| self.of(*number).is_none())
            .ok_or("There are as many places up here as there can be")?;
        self.changes += 1;
        self.up.push(StandingPlace {
            number,
            token,
            owner: owner.to_owned(),
            place,
        });
        Ok(number)
    }

    /// Has a place stand under a number, or none, whoever it is of: as a recording says.
    pub fn set(&mut self, number: u32, place: Option<Mod>) {
        self.up.retain(|it| it.number != number);
        self.changes += 1;
        if let Some(place) = place {
            self.up.push(StandingPlace {
                number,
                token: 0,
                owner: String::new(),
                place,
            });
        }
    }

    /// Whether whoever holds a device may take a place down: its owner may, and a moderator
    /// any.
    pub fn may_take_down(&self, number: u32, token: u64, moderates: bool) -> bool {
        self.of(number)
            .is_some_and(|it| moderates || token != 0 && it.token == token)
    }

    /// Takes a place down for the holder of a device. Returns what it was called, or why it
    /// still stands, in words for them.
    pub fn take_down(
        &mut self,
        number: u32,
        token: u64,
        moderates: bool,
    ) -> Result<String, &'static str> {
        let Some(it) = self.of(number) else {
            return Err("That place is not up any more");
        };
        if !self.may_take_down(number, token, moderates) {
            return Err("Only whoever put a place up can take it down");
        }
        let title = it.place.title.clone();
        self.up.retain(|it| it.number != number);
        self.changes += 1;
        Ok(title)
    }
}

/// A place as the text of a mod, as it was sent but for its remarks.
fn text_of(place: &Mod) -> String {
    let mut text = format!("mod {}\ntitle {}\n", place.id, place.title);
    if !place.by.is_empty() {
        text.push_str(&format!("by {}\n", place.by));
    }
    if !place.about.is_empty() {
        text.push_str(&format!("about {}\n", place.about));
    }
    text.push_str(&format!(
        "version {}\nfor {}\n{}",
        place.version,
        ow_mods::INTERFACE_VERSION,
        place.things_text
    ));
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MessageKind, message_kind};

    fn camp(id: &str, tents: usize) -> Mod {
        let mut text = format!("mod {id}\ntitle Camp {id}\nby Ann\nversion 1\nfor 1\n");
        for number in 0..tents {
            text.push_str(&format!(
                "place t{number} tent 34.0{number} -118.5 90 sized 2\n"
            ));
        }
        text.push_str("person ann 34 -118.5 0\nsays ann Hello.\n");
        place_from(&text).unwrap()
    }

    #[test]
    fn asks_round_trip() {
        for ask in [PlaceAsk::Put("mod a".to_owned()), PlaceAsk::TakeDown(300)] {
            let bytes = ask.encode();
            assert_eq!(message_kind(&bytes), Some(MessageKind::PlaceAsk));
            assert_eq!(PlaceAsk::decode(&bytes), Ok(ask));
            for short in 0..bytes.len() {
                assert!(PlaceAsk::decode(&bytes[..short]).is_err());
            }
        }
        let long = PlaceAsk::Put("x".repeat(MOST_PUT_BYTES + 1));
        assert!(PlaceAsk::decode(&long.encode()).is_err());
    }

    #[test]
    fn a_place_is_put_up_changed_and_taken_down_by_its_owner() {
        let mut list = PlaceList::default();
        let number = list.put(7, "Ann", camp("a", 1), 4).unwrap();
        assert_eq!(list.put(7, "Ann", camp("a", 2), 4), Ok(number));
        assert_eq!(list.changes(), 2);
        assert_eq!(list.put(7, "Ann", camp("a", 2), 4), Ok(number));
        assert_eq!(list.changes(), 2, "the same again changes nothing");
        assert_eq!(list.put(8, "Bo", camp("a", 1), 4), Ok(2));
        assert!(list.take_down(number, 8, false).is_err());
        assert!(!list.may_take_down(number, 0, false));
        assert_eq!(list.take_down(number, 7, false), Ok("Camp a".to_owned()));
        assert!(list.take_down(2, 9, true).is_ok() && list.is_empty());
    }

    #[test]
    fn there_is_a_most_for_each_and_for_all() {
        let mut list = PlaceList::default();
        for (token, id) in [(1, "a"), (1, "b")] {
            list.put(token, "Ann", camp(id, 1), 2).unwrap();
        }
        assert!(list.put(1, "Ann", camp("c", 1), 2).is_err());
        assert!(list.put(3, "Cy", camp("a", 1), 0).is_err());
        for token in 2..8 {
            list.put(token, "Bo", camp("a", 1), 2).unwrap();
        }
        assert_eq!(list.len(), MOST_PUT_UP);
        assert!(list.put(9, "Di", camp("a", 1), 2).is_err());
        assert!(list.put(2, "Bo", camp("a", 3), 2).is_ok(), "but changing");
    }

    #[test]
    fn a_list_is_read_back_as_it_was_written() {
        let mut list = PlaceList::default();
        list.put(7, "Ann B", camp("a", 2), 4).unwrap();
        list.put(0, "Bo", camp("b", 1), 4).unwrap();
        let text = list.to_text();
        let back = PlaceList::parse(&text).unwrap();
        assert_eq!(back.to_text(), text);
        assert!(back.iter().eq(list.iter()));
        assert_eq!(PlaceList::parse(HEADING).unwrap().changes(), 0);
        for bad in [
            text.replace("place up 1", "place up 9"),
            text.replace("place up 2", "place up 1"),
            text.replace(END, ""),
            text.replace("tent", "ufo"),
            text.replace("version 1", "script\nend script"),
        ] {
            assert!(PlaceList::parse(&bad).is_err(), "{bad}");
        }
    }
}
