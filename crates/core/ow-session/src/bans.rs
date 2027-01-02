//! Who may not come back, as a list that can be kept in a file.
//!
//! The text has one ban to a line: the private number of the player's
//! device in hexadecimal, `-` where none is known, a space, and the name.
//! Empty lines and lines beginning with `#` are left out.

use crate::lobby::clean_name;
use std::fmt;

/// What a list of bans begins with when written out.
const HEADING: &str = "# Banned players: device number (or -) and name, one to a line.\n";
/// What stands for a device number that is not known.
const NO_TOKEN: &str = "-";

/// Someone who may not come back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ban {
    /// The name they went by, which nobody may join under.
    pub name: String,
    /// The private number of their device, or 0 when it is not known.
    pub token: u64,
}

/// Everyone who may not come back.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BanList {
    bans: Vec<Ban>,
}

/// A line of a list of bans that does not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BanError {
    /// The line's number, from 1.
    pub line: usize,
}

impl fmt::Display for BanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "line {} is not a device number (or -), a space and a name",
            self.line
        )
    }
}

impl std::error::Error for BanError {}

impl BanList {
    /// Reads a list written by [`BanList::to_text`] or by hand. One line
    /// that does not read fails the whole list, so that nobody banned is
    /// let in unnoticed.
    pub fn parse(text: &str) -> Result<Self, BanError> {
        let mut list = Self::default();
        for (index, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let problem = || BanError { line: index + 1 };
            let (token, name) = line.split_once(' ').ok_or_else(problem)?;
            let token = if token == NO_TOKEN {
                0
            } else {
                u64::from_str_radix(token, 16).map_err(|_| problem())?
            };
            list.add(Ban {
                name: clean_name(name).ok_or_else(problem)?,
                token,
            });
        }
        Ok(list)
    }

    /// The list as text.
    pub fn to_text(&self) -> String {
        let mut text = HEADING.to_owned();
        for ban in &self.bans {
            if ban.token == 0 {
                text.push_str(NO_TOKEN);
            } else {
                text.push_str(&format!("{:016x}", ban.token));
            }
            text.push(' ');
            text.push_str(&ban.name);
            text.push('\n');
        }
        text
    }

    /// Adds a ban, unless the same one is there.
    pub fn add(&mut self, ban: Ban) {
        if !self.bans.contains(&ban) {
            self.bans.push(ban);
        }
    }

    /// Lifts every ban on a name, and with it on the devices it was
    /// banned with. Returns how many there were.
    pub fn lift(&mut self, name: &str) -> usize {
        let before = self.bans.len();
        self.bans.retain(|ban| ban.name != name);
        before - self.bans.len()
    }

    /// Whether someone of this name, on a device of this number, may not
    /// come in. A number of 0 is nobody's.
    pub fn holds(&self, name: &str, token: u64) -> bool {
        self.bans
            .iter()
            .any(|ban| ban.name == name || (token != 0 && ban.token == token))
    }

    /// How many bans there are.
    pub fn len(&self) -> usize {
        self.bans.len()
    }

    /// Whether nobody is banned.
    pub fn is_empty(&self) -> bool {
        self.bans.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two() -> BanList {
        let mut list = BanList::default();
        for (name, token) in [("Bo the Loud", 0xBEEF), ("Cy", 0)] {
            list.add(Ban {
                name: name.to_owned(),
                token,
            });
        }
        list
    }

    #[test]
    fn a_ban_holds_by_name_and_by_device() {
        let list = two();
        assert!(list.holds("Bo the Loud", 1));
        assert!(list.holds("Somebody else", 0xBEEF));
        assert!(list.holds("Cy", 7));
        assert!(!list.holds("Ada", 7));
        assert!(!list.holds("Ada", 0), "no number is nobody's");
    }

    #[test]
    fn a_list_reads_back_as_it_was_written() {
        let list = two();
        assert_eq!(BanList::parse(&list.to_text()), Ok(list));
        assert_eq!(
            BanList::parse(&BanList::default().to_text()),
            Ok(BanList::default())
        );
    }

    #[test]
    fn a_line_that_does_not_read_fails_the_list_with_its_number() {
        for bad in ["Bo", "xyz Bo", "beef  "] {
            assert_eq!(
                BanList::parse(&format!("# note\n- Cy\n{bad}\n")),
                Err(BanError { line: 3 }),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn lifting_a_ban_lets_the_device_in_again() {
        let mut list = two();
        assert_eq!(list.lift("Bo the Loud"), 1);
        assert!(!list.holds("Bo the Loud", 0xBEEF));
        assert_eq!(list.lift("Bo the Loud"), 0);
        assert_eq!(list.len(), 1);
    }
}
