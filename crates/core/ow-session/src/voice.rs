//! What one player says aloud, on its way to those near them.
//!
//! A client sends [`Speech`] to the server a frame at a time, and the
//! server passes it on to whoever may hear it. Both send it unreliably: a
//! frame that comes late is no use, and the next is on its way.

use crate::NetId;
use crate::lobby::{begin, open};
use ow_wire::WireError;

/// The four bytes a [`Speech`] begins with.
pub const SPEECH_MAGIC: [u8; 4] = *b"OWSP";
/// The most bytes of packed sound one [`Speech`] carries.
pub const MAX_SPEECH_BYTES: usize = 512;

/// One frame of what a player says: 20 ms of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Speech {
    /// The entity that is the player speaking. The server fills it in, and
    /// takes no client's word for it.
    pub speaker: NetId,
    /// The frame's place among all this player has said, going up by one
    /// with each, so that a listener can put them in order and tell when
    /// one is lost.
    pub sequence: u32,
    /// The form `packed` is in, numbered as the voice codec port numbers
    /// them. The server does not look inside.
    pub format: u8,
    /// The sound, packed by a voice codec.
    pub packed: Vec<u8>,
}

impl Speech {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = begin(SPEECH_MAGIC);
        w.varint(self.speaker.0);
        w.u32(self.sequence);
        w.u8(self.format);
        w.bytes(&self.packed);
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed or longer than
    /// [`MAX_SPEECH_BYTES`].
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = open(bytes, SPEECH_MAGIC)?;
        let speech = Self {
            speaker: NetId(r.varint()?),
            sequence: r.u32()?,
            format: r.u8()?,
            packed: r.bytes()?.to_vec(),
        };
        if speech.packed.len() > MAX_SPEECH_BYTES {
            return Err(WireError::BlockTooLarge(speech.packed.len() as u64));
        }
        Ok(speech)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MessageKind, message_kind};

    #[test]
    fn speech_survives_the_wire_and_too_much_of_it_is_refused() {
        let speech = Speech {
            speaker: NetId(9),
            sequence: 70_000,
            format: 2,
            packed: vec![7; 60],
        };
        let bytes = speech.encode();
        assert!(bytes.len() < 80, "{} bytes", bytes.len());
        assert_eq!(message_kind(&bytes), Some(MessageKind::Speech));
        assert_eq!(Speech::decode(&bytes), Ok(speech.clone()));
        for cut in 0..bytes.len() {
            assert!(Speech::decode(&bytes[..cut]).is_err());
        }
        let long = Speech {
            packed: vec![0; MAX_SPEECH_BYTES + 1],
            ..speech
        };
        assert!(Speech::decode(&long.encode()).is_err());
    }
}
