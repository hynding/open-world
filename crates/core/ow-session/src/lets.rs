//! Who has the shops of the town, as a server tells its players each morning.
//!
//! Which businesses there are follows from the day and the numbers in the tiles
//! ([`Lets::now`]), so that the day and the rules are all that is sent. Whoever draws the town
//! reads the same shops out of the same tiles as the server does.

use ow_built::Lets;
use ow_wire::{ByteReader, ByteWriter, WireError};

/// The first bytes of a [`ShopLets`].
pub const LETS_MAGIC: [u8; 4] = *b"OWLT";
/// The version of the message this build writes and reads.
pub const LETS_FORMAT_VERSION: u32 = 1;

/// Who has the shops from now on.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShopLets {
    /// The day and the rules it follows from; `None` where all shops stay as the map has them.
    pub lets: Option<Lets>,
}

impl ShopLets {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in LETS_MAGIC {
            w.u8(byte);
        }
        w.varint(u64::from(LETS_FORMAT_VERSION));
        w.bool(self.lets.is_some());
        if let Some(lets) = &self.lets {
            lets.write(&mut w);
        }
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = ByteReader::new(bytes);
        for expected in LETS_MAGIC {
            if r.u8()? != expected {
                return Err(WireError::WrongMagic);
            }
        }
        let version = r.varint()?;
        if version != u64::from(LETS_FORMAT_VERSION) {
            return Err(WireError::UnsupportedVersion(
                version.min(u64::from(u32::MAX)) as u32,
            ));
        }
        let has_any = r.bool()?;
        let lets = has_any.then(|| Lets::read(&mut r)).transpose()?;
        if !r.is_finished() {
            return Err(WireError::BlockTooLarge(r.remaining() as u64));
        }
        Ok(Self { lets })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MessageKind, message_kind};

    #[test]
    fn it_comes_back_and_half_of_it_does_not() {
        let lets = Lets {
            day: 20_000,
            follow: vec![vec![1, 1, 0], vec![]],
            held: vec![ow_built::Held { seed: 4, turn: 1 }],
            ..Lets::default()
        };
        for told in [ShopLets::default(), ShopLets { lets: Some(lets) }] {
            let bytes = told.encode();
            assert_eq!(message_kind(&bytes), Some(MessageKind::Lets));
            assert_eq!(ShopLets::decode(&bytes), Ok(told));
            for end in 0..bytes.len() {
                assert!(ShopLets::decode(&bytes[..end]).is_err());
            }
        }
    }
}
