//! Places where nobody can be harmed, as a list that can be kept in a file.
//!
//! The text has one place to a line: latitude and longitude in degrees, how far it reaches in
//! metres, and its name. Empty lines and lines beginning with `#` are left out.

use crate::lobby::clean_name;
use std::fmt;

const HEADING: &str = "# Places where nobody can be harmed: latitude, longitude, how far it \
                       reaches in metres, and name.\n";
/// How far a place reaches at least and at most, in metres.
pub const SAFE_WITHIN_M: (f64, f64) = (5.0, 5_000.0);
/// The most places there are.
const PLACES_MOST: usize = 64;

/// A round place where nobody can be harmed.
#[derive(Debug, Clone, PartialEq)]
pub struct SafePlace {
    /// What it is called.
    pub name: String,
    /// The latitude of its middle, in degrees.
    pub latitude_deg: f64,
    /// The longitude of its middle, in degrees.
    pub longitude_deg: f64,
    /// How far it reaches from there over the ground, in metres.
    pub within_m: f64,
}

impl SafePlace {
    /// Reads a place as it stands on a line.
    pub fn parse(line: &str) -> Option<Self> {
        let mut words = line.trim().splitn(4, ' ');
        let mut number = |least: f64, most: f64| {
            let number = words.next()?.parse::<f64>().ok()?;
            (least..=most).contains(&number).then_some(number)
        };
        Some(Self {
            latitude_deg: number(-90.0, 90.0)?,
            longitude_deg: number(-180.0, 180.0)?,
            within_m: number(SAFE_WITHIN_M.0, SAFE_WITHIN_M.1)?,
            name: clean_name(words.next()?)?,
        })
    }
}

impl fmt::Display for SafePlace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:.6} {:.6} {} {}",
            self.latitude_deg, self.longitude_deg, self.within_m, self.name
        )
    }
}

/// Every such place.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SafePlaces {
    places: Vec<SafePlace>,
}

/// A line of a list of safe places that does not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SafePlaceError {
    /// The line's number, from 1.
    pub line: usize,
}

impl fmt::Display for SafePlaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (least_m, most_m) = SAFE_WITHIN_M;
        write!(
            f,
            "line {} is not a latitude, a longitude, a reach of {least_m} to {most_m} m and a name",
            self.line
        )
    }
}

impl std::error::Error for SafePlaceError {}

impl SafePlaces {
    /// Reads a list written by [`SafePlaces::to_text`] or by hand. One line that does not read
    /// fails the whole list, so that no place is unsafe unnoticed.
    pub fn parse(text: &str) -> Result<Self, SafePlaceError> {
        let mut list = Self::default();
        for (index, line) in text.lines().enumerate() {
            if line.trim().is_empty() || line.trim().starts_with('#') {
                continue;
            }
            let problem = SafePlaceError { line: index + 1 };
            let place = SafePlace::parse(line).ok_or(problem.clone())?;
            if !list.add(place) {
                return Err(problem);
            }
        }
        Ok(list)
    }

    /// The list as text.
    pub fn to_text(&self) -> String {
        let lines = self.places.iter().map(|place| format!("{place}\n"));
        std::iter::once(HEADING.to_owned()).chain(lines).collect()
    }

    /// Adds a place, instead of an earlier one of the same name. Returns whether there was room.
    pub fn add(&mut self, place: SafePlace) -> bool {
        self.remove(&place.name);
        let has_room = self.places.len() < PLACES_MOST;
        if has_room {
            self.places.push(place);
        }
        has_room
    }

    /// Takes the place of this name out, in whatever letters it is written. Returns whether
    /// there was one.
    pub fn remove(&mut self, name: &str) -> bool {
        let before = self.places.len();
        let name = name.trim().to_lowercase();
        self.places
            .retain(|place| place.name.to_lowercase() != name);
        self.places.len() < before
    }

    /// Every one of them.
    pub fn iter(&self) -> impl Iterator<Item = &SafePlace> {
        self.places.iter()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.places.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_reads_back_as_it_was_written() {
        let text = "# by hand\n34.01 -118.5 50 The square\n\n34 -118 7.5 Yard\n";
        let list = SafePlaces::parse(text).unwrap();
        assert_eq!(list.iter().count(), 2);
        assert_eq!(list.iter().next().unwrap().name, "The square");
        assert_eq!(SafePlaces::parse(&list.to_text()), Ok(list));
    }

    #[test]
    fn a_line_that_does_not_read_fails_the_list_with_its_number() {
        for bad in [
            "34 -118 50",
            "91 0 50 A",
            "34 -118 1 A",
            "34 x 50 A",
            "NaN 0 50 A",
        ] {
            let text = format!("# note\n{bad}\n");
            assert_eq!(SafePlaces::parse(&text), Err(SafePlaceError { line: 2 }));
        }
    }

    #[test]
    fn a_place_of_the_same_name_takes_the_place_of_the_first() {
        let mut list = SafePlaces::parse("34 -118 50 Yard\n").unwrap();
        assert!(list.add(SafePlace::parse("34 -118 80 Yard").unwrap()));
        assert_eq!(list.iter().map(|place| place.within_m).sum::<f64>(), 80.0);
        assert!(list.remove("yard") && list.is_empty() && !list.remove("yard"));
    }
}
