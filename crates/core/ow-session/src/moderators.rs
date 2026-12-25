//! Who may put others out, as a list that can be kept in a file.
//!
//! Written out it is one moderator to a line: the private number of the
//! player's device in hexadecimal, a space, and the name they went by when
//! they were appointed. Empty lines and lines beginning with `#` are left
//! out. A moderator is known by the device alone: anybody can take a name.

use crate::lobby::clean_name;
use std::fmt;

/// What a list of moderators begins with when written out.
const HEADING: &str = "# Moderators: device number and name, one to a line.\n";

/// Everyone who may put others out.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModeratorList {
    /// Each one's device number and name.
    moderators: Vec<(u64, String)>,
}

/// A line of a list of moderators that does not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModeratorError {
    /// The line's number, from 1.
    pub line: usize,
}

impl fmt::Display for ModeratorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "line {} is not a device number, a space and a name",
            self.line
        )
    }
}

impl std::error::Error for ModeratorError {}

impl ModeratorList {
    /// Reads a list written by [`ModeratorList::to_text`] or by hand.
    pub fn parse(text: &str) -> Result<Self, ModeratorError> {
        let mut list = Self::default();
        for (index, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let read = line.split_once(' ').and_then(|(token, name)| {
                let token = u64::from_str_radix(token, 16).ok()?;
                Some((token, clean_name(name)?))
            });
            let appointed = read.is_some_and(|(token, name)| list.appoint(token, &name));
            if !appointed {
                return Err(ModeratorError { line: index + 1 });
            }
        }
        Ok(list)
    }

    /// The list as text.
    pub fn to_text(&self) -> String {
        let mut text = HEADING.to_owned();
        for (token, name) in &self.moderators {
            text.push_str(&format!("{token:016x} {name}\n"));
        }
        text
    }

    /// Makes whoever holds the device of this number a moderator. Returns
    /// false for 0, which is the number of no device.
    pub fn appoint(&mut self, token: u64, name: &str) -> bool {
        if token == 0 {
            return false;
        }
        self.moderators.retain(|(other, _)| *other != token);
        self.moderators.push((token, name.to_owned()));
        true
    }

    /// Dismisses every moderator who was appointed under a name. Returns
    /// how many there were.
    pub fn dismiss(&mut self, name: &str) -> usize {
        let before = self.moderators.len();
        self.moderators
            .retain(|(_, other)| other.to_lowercase() != name.to_lowercase());
        before - self.moderators.len()
    }

    /// Whether the device of this number is a moderator's.
    pub fn holds(&self, token: u64) -> bool {
        token != 0 && self.moderators.iter().any(|(other, _)| *other == token)
    }

    /// How many moderators there are.
    pub fn len(&self) -> usize {
        self.moderators.len()
    }

    /// Whether there are none.
    pub fn is_empty(&self) -> bool {
        self.moderators.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_reads_back_as_it_was_written() {
        let mut list = ModeratorList::default();
        assert!(list.appoint(0xbeef, "Ann"));
        assert!(list.appoint(7, "Bo B"));
        assert!(!list.appoint(0, "Nobody"));
        let read = ModeratorList::parse(&list.to_text()).unwrap();
        assert_eq!(read, list);
        assert!(read.holds(7) && read.holds(0xbeef) && !read.holds(8) && !read.holds(0));
    }

    #[test]
    fn a_device_is_listed_once_and_is_dismissed_by_name() {
        let mut list = ModeratorList::default();
        list.appoint(7, "Bo");
        list.appoint(7, "Bobby");
        assert_eq!(list.len(), 1);
        assert_eq!(list.dismiss("bo"), 0);
        assert_eq!(list.dismiss("bobby"), 1);
        assert!(list.is_empty());
    }

    #[test]
    fn a_line_that_does_not_read_names_its_place() {
        for (text, line) in [
            ("7 Bo\nx Cy\n", 2),
            ("7\n", 1),
            ("- Bo\n", 1),
            ("0 Bo\n", 1),
        ] {
            assert_eq!(ModeratorList::parse(text), Err(ModeratorError { line }));
        }
    }
}
