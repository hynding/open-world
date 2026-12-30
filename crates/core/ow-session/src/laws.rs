//! The laws of a world, as they are asked for and told of while it is played.
//!
//! The [`crate::Welcome`] has the rules a world starts by. A player may ask for
//! others, where the world is theirs, and the server tells everybody what
//! holds from then on.

use ow_wire::{ByteReader, ByteWriter, WireError};

/// The first bytes of a [`WorldLaws`].
pub const LAWS_MAGIC: [u8; 4] = *b"OWLW";
/// The version of the message this build writes and reads.
pub const LAWS_FORMAT_VERSION: u32 = 1;
/// The longest rules a player may ask for, in bytes.
pub const MOST_ASKED_BYTES: usize = 2_048;

/// What a player wants to be different from how the world was set up.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Wanted {
    /// Whether everything goes by the arcade presets, or by the realistic ones; `None`
    /// for those the world was set up with.
    pub arcade: Option<bool>,
    /// Rules to lay over those, as the text of a rule set.
    pub rules: String,
}

/// Word about the laws of a world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldLaws {
    /// A player asks for these in place of whatever was asked for before.
    Ask(Wanted),
    /// The server says what the rules are from now on: all of them, as the text of a rule
    /// set.
    InForce(String),
    /// The server says to whoever asked why things stay as they are.
    Refused(String),
}

impl Wanted {
    /// Writes it down.
    pub fn write(&self, w: &mut ByteWriter) {
        w.u8(match self.arcade {
            None => 0,
            Some(false) => 1,
            Some(true) => 2,
        });
        w.string(&self.rules);
    }

    /// Reads what [`Self::write`] wrote.
    pub fn read(r: &mut ByteReader<'_>) -> Result<Self, WireError> {
        let arcade = match r.u8()? {
            0 => None,
            1 => Some(false),
            2 => Some(true),
            other => return Err(WireError::UnknownTag(other)),
        };
        let rules = r.string()?;
        if rules.len() > MOST_ASKED_BYTES {
            return Err(WireError::BlockTooLarge(rules.len() as u64));
        }
        Ok(Self {
            arcade,
            rules: rules.to_owned(),
        })
    }
}

impl WorldLaws {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in LAWS_MAGIC {
            w.u8(byte);
        }
        w.varint(u64::from(LAWS_FORMAT_VERSION));
        match self {
            Self::Ask(wanted) => {
                w.u8(0);
                wanted.write(&mut w);
            }
            Self::InForce(rules) => {
                w.u8(1);
                w.string(rules);
            }
            Self::Refused(why) => {
                w.u8(2);
                w.string(why);
            }
        }
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = ByteReader::new(bytes);
        for expected in LAWS_MAGIC {
            if r.u8()? != expected {
                return Err(WireError::WrongMagic);
            }
        }
        let version = r.varint()?;
        if version != u64::from(LAWS_FORMAT_VERSION) {
            return Err(WireError::UnsupportedVersion(
                version.min(u64::from(u32::MAX)) as u32,
            ));
        }
        let laws = match r.u8()? {
            0 => Self::Ask(Wanted::read(&mut r)?),
            1 => Self::InForce(r.string()?.to_owned()),
            2 => Self::Refused(r.string()?.to_owned()),
            other => return Err(WireError::UnknownTag(other)),
        };
        if !r.is_finished() {
            return Err(WireError::BlockTooLarge(r.remaining() as u64));
        }
        Ok(laws)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_message_comes_back_and_half_of_one_does_not() {
        for arcade in [None, Some(false), Some(true)] {
            let ask = WorldLaws::Ask(Wanted {
                arcade,
                rules: "world.gravity_m_s2 1.62\n".to_owned(),
            });
            let bytes = ask.encode();
            assert_eq!(WorldLaws::decode(&bytes), Ok(ask));
            for end in 0..bytes.len() {
                assert!(WorldLaws::decode(&bytes[..end]).is_err());
            }
        }
        for told in [
            WorldLaws::InForce("a 1\n".to_owned()),
            WorldLaws::Refused("No".to_owned()),
        ] {
            assert_eq!(WorldLaws::decode(&told.encode()), Ok(told));
        }
    }

    #[test]
    fn a_player_cannot_ask_for_a_book_of_rules() {
        let ask = WorldLaws::Ask(Wanted {
            arcade: None,
            rules: "a".repeat(MOST_ASKED_BYTES + 1),
        });
        assert!(WorldLaws::decode(&ask.encode()).is_err());
    }
}
