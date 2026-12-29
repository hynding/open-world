//! Files that a player gives to others and takes from them.
//!
//! What the game keeps for itself goes into storage. A file that is meant for somebody else
//! has to come where the player can get at it: a folder on a computer, or the downloads of a
//! browser. How it goes on from there is no matter of the game's.

use std::fmt;

/// The longest file that is taken from a player, in bytes.
pub const MAX_TAKEN_BYTES: usize = 1024 * 1024;
/// The most files that are taken at once.
pub const MAX_TAKEN: usize = 32;
/// The longest name of a file that is given or taken, in bytes.
const MAX_NAME_BYTES: usize = 100;

/// Why a file was not given or not taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileError {
    /// The name is not one a file can go by everywhere.
    BadName(String),
    /// The platform would not do it; the text says why.
    Refused(String),
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadName(name) => write!(f, "a file cannot be called {name:?}"),
            Self::Refused(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for FileError {}

/// A file that a player gave the game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TakenFile {
    /// What it is called, without any folder.
    pub name: String,
    /// What is in it.
    pub bytes: Vec<u8>,
}

/// True for a name a file can go by on every system: letters, digits, dashes, underscores and
/// dots, with no dot at either end. Every adapter applies this before it gives a file away.
pub fn is_plain_file_name(name: &str) -> bool {
    let is_plain = |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.');
    !name.is_empty()
        && name.len() <= MAX_NAME_BYTES
        && name.bytes().all(is_plain)
        && !name.starts_with('.')
        && !name.ends_with('.')
}

/// What the core needs to pass files between players and the game.
pub trait FilePort: Send {
    /// Gives the player a file under a name, in place of any earlier one of that name.
    /// Returns where they find it, in a few words for them.
    fn give(&mut self, name: &str, bytes: &[u8]) -> Result<String, FileError>;
    /// Asks the player for files whose names end so, such as `.scenario`. What comes of it
    /// arrives through [`FilePort::poll`], if anything does: they may choose none. Returns
    /// what they have to do, in a few words for them; empty where they are shown.
    fn ask(&mut self, ending: &str) -> Result<String, FileError>;
    /// Collects the files that have come since the last call, none of them longer than
    /// [`MAX_TAKEN_BYTES`].
    fn poll(&mut self) -> Vec<TakenFile>;
}

#[cfg(test)]
mod tests {
    use super::is_plain_file_name;

    #[test]
    fn names_that_lead_elsewhere_are_not_plain() {
        for good in ["pier-dash.scenario", "a", "A_1.b.c"] {
            assert!(is_plain_file_name(good), "{good}");
        }
        for bad in [
            "", ".", "..", ".hidden", "a.", "a/b", "a\\b", "c:x", "a b", "\u{f1}",
        ] {
            assert!(!is_plain_file_name(bad), "{bad}");
        }
        assert!(!is_plain_file_name(&"x".repeat(101)));
    }
}
