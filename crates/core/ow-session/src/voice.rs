//! What one player says aloud, on its way to those near them.
//!
//! A client sends [`Speech`] to the server a frame at a time, and the
//! server passes it on to whoever may hear it. Both send it unreliably: a
//! frame that comes late is no use, and the next is on its way. A server
//! whose neighbour has players near the speaker gives the frame to that
//! server too, as a [`SpeechAcross`].

use crate::NetId;
use crate::lobby::{begin, open};
use ow_math::DVec3;
use ow_wire::WireError;

/// The four bytes a [`Speech`] begins with.
pub const SPEECH_MAGIC: [u8; 4] = *b"OWSP";
/// The most bytes of packed sound one [`Speech`] carries.
pub const MAX_SPEECH_BYTES: usize = 512;
/// How many frames back the one is that a [`Speech`] says again. Two, so that
/// two lost in a row are both made good.
pub const SPEECH_AGAIN: u32 = 2;
/// The four bytes a [`SpeechAcross`] begins with.
pub const SPEECH_ACROSS_MAGIC: [u8; 4] = *b"OWSA";
/// The most devices a [`SpeechAcross`] lists as blocked.
pub const MAX_BLOCKED_ACROSS: usize = 64;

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
    /// The frame [`SPEECH_AGAIN`] before this one once more, in case it was
    /// lost, or empty.
    pub again: Vec<u8>,
}

impl Speech {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = begin(SPEECH_MAGIC);
        w.varint(self.speaker.0);
        w.u32(self.sequence);
        w.u8(self.format);
        w.bytes(&self.packed);
        w.bytes(&self.again);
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
            again: r.bytes()?.to_vec(),
        };
        let longest = speech.packed.len().max(speech.again.len());
        if longest > MAX_SPEECH_BYTES {
            return Err(WireError::BlockTooLarge(longest as u64));
        }
        Ok(speech)
    }
}

/// One frame of what a player near an edge says, as their server gives it
/// to the neighbour on the other side.
#[derive(Debug, Clone, PartialEq)]
pub struct SpeechAcross {
    /// What the speaker's server calls itself.
    pub from: String,
    /// The private number of the speaker's device, by which those who have
    /// muted them know them; 0 if it has none.
    pub token: u64,
    /// The private numbers of the devices the speaker has blocked, whose
    /// players are not to hear them. At most [`MAX_BLOCKED_ACROSS`] are
    /// sent.
    pub blocked: Vec<u64>,
    /// Where the speaker is, in Earth-centred metres. Whoever reads it
    /// must not trust it to be a number.
    pub at: DVec3,
    /// What they say. The speaker is named by the entity they are on their
    /// own server.
    pub speech: Speech,
}

impl SpeechAcross {
    /// Encodes the message with the key the servers share.
    pub fn encode(&self, key: u64) -> Vec<u8> {
        let mut w = begin(SPEECH_ACROSS_MAGIC);
        w.u64(key);
        w.string(&self.from);
        w.u64(self.token);
        let blocked = &self.blocked[..self.blocked.len().min(MAX_BLOCKED_ACROSS)];
        w.varint(blocked.len() as u64);
        for token in blocked {
            w.u64(*token);
        }
        w.f64(self.at.x);
        w.f64(self.at.y);
        w.f64(self.at.z);
        w.bytes(&self.speech.encode());
        w.into_bytes()
    }

    /// Decodes the message and the key it came with, rejecting anything
    /// malformed or too long.
    pub fn decode(bytes: &[u8]) -> Result<(u64, Self), WireError> {
        let mut r = open(bytes, SPEECH_ACROSS_MAGIC)?;
        let key = r.u64()?;
        let from = r.string()?.to_owned();
        let token = r.u64()?;
        let count = r.count(8)?;
        if count > MAX_BLOCKED_ACROSS {
            return Err(WireError::BlockTooLarge(count as u64));
        }
        let mut blocked = Vec::with_capacity(count);
        for _ in 0..count {
            blocked.push(r.u64()?);
        }
        let at = DVec3::new(r.f64()?, r.f64()?, r.f64()?);
        let speech = Speech::decode(r.bytes()?)?;
        Ok((
            key,
            Self {
                from,
                token,
                blocked,
                at,
                speech,
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speech_for_a_neighbour_survives_the_wire_with_its_key() {
        let across = SpeechAcross {
            from: "West".to_owned(),
            token: 21,
            blocked: vec![4, 5],
            at: DVec3::new(-2.5e6, -4.6e6, 3.5e6),
            speech: Speech {
                speaker: NetId(9),
                sequence: 3,
                format: 2,
                packed: vec![7; 60],
                again: Vec::new(),
            },
        };
        let bytes = across.encode(5);
        assert_eq!(message_kind(&bytes), Some(MessageKind::SpeechAcross));
        assert_eq!(SpeechAcross::decode(&bytes), Ok((5, across.clone())));
        for cut in 0..bytes.len() {
            assert!(SpeechAcross::decode(&bytes[..cut]).is_err());
        }
        let mut many = across;
        many.blocked = vec![1; MAX_BLOCKED_ACROSS + 9];
        let (_, read) = SpeechAcross::decode(&many.encode(5)).unwrap();
        assert_eq!(read.blocked.len(), MAX_BLOCKED_ACROSS);
    }
    use crate::{MessageKind, message_kind};

    #[test]
    fn speech_survives_the_wire_and_too_much_of_it_is_refused() {
        let speech = Speech {
            speaker: NetId(9),
            sequence: 70_000,
            format: 2,
            packed: vec![7; 60],
            again: vec![8; 58],
        };
        let bytes = speech.encode();
        assert!(bytes.len() < 140, "{} bytes", bytes.len());
        assert_eq!(message_kind(&bytes), Some(MessageKind::Speech));
        assert_eq!(Speech::decode(&bytes), Ok(speech.clone()));
        for cut in 0..bytes.len() {
            assert!(Speech::decode(&bytes[..cut]).is_err());
        }
        let long = Speech {
            packed: vec![0; MAX_SPEECH_BYTES + 1],
            ..speech.clone()
        };
        assert!(Speech::decode(&long.encode()).is_err());
        let long = Speech {
            again: vec![0; MAX_SPEECH_BYTES + 1],
            ..speech
        };
        assert!(Speech::decode(&long.encode()).is_err());
    }
}
