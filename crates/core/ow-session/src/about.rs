//! Asking a server about itself without joining it, and lists of servers.

use crate::lobby::{begin, clean_name, open};
use ow_wire::WireError;

/// The first bytes of an [`Ask`].
pub const ASK_MAGIC: [u8; 4] = *b"OWAS";
/// The first bytes of an [`About`].
pub const ABOUT_MAGIC: [u8; 4] = *b"OWAB";

/// What someone who has not joined sends to hear about a server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ask;

impl Ask {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        begin(ASK_MAGIC).into_bytes()
    }
}

/// What a server says of itself to whoever asks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct About {
    /// The version of the play messages the server speaks.
    pub play_version: u32,
    /// What the server calls itself.
    pub name: String,
    /// How many players are in the session.
    pub players: u32,
    /// How many it holds.
    pub max_players: u32,
    /// Whether only invited players may come in.
    pub by_invitation: bool,
}

impl About {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = begin(ABOUT_MAGIC);
        w.varint(u64::from(self.play_version));
        w.string(&self.name);
        w.varint(u64::from(self.players));
        w.varint(u64::from(self.max_players));
        w.bool(self.by_invitation);
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = open(bytes, ABOUT_MAGIC)?;
        let count = |r: &mut ow_wire::ByteReader<'_>| -> Result<u32, WireError> {
            Ok(r.varint()?.min(u64::from(u32::MAX)) as u32)
        };
        let play_version = count(&mut r)?;
        // Whatever a stranger's server says is shown, so it is cleaned.
        let name = clean_name(r.string()?).unwrap_or_default();
        Ok(Self {
            play_version,
            name,
            players: count(&mut r)?,
            max_players: count(&mut r)?,
            by_invitation: r.bool()?,
        })
    }
}

/// Reads a list of servers: an address to a line, with anything after a
/// space left out, and so are empty lines and lines beginning with `#`. An
/// address given twice counts once.
pub fn parse_servers(text: &str) -> Vec<String> {
    let mut servers: Vec<String> = Vec::new();
    for line in text.lines() {
        let address = line.split_whitespace().next().unwrap_or_default();
        if !address.is_empty()
            && !address.starts_with('#')
            && !servers.iter().any(|known| known == address)
        {
            servers.push(address.to_owned());
        }
    }
    servers
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MessageKind, message_kind};

    #[test]
    fn what_a_server_says_of_itself_survives_the_wire() {
        let about = About {
            play_version: 16,
            name: "The bay".to_owned(),
            players: 3,
            max_players: 32,
            by_invitation: true,
        };
        let bytes = about.encode();
        assert_eq!(message_kind(&bytes), Some(MessageKind::About));
        assert_eq!(About::decode(&bytes), Ok(about));
        for cut in 0..bytes.len() {
            assert!(About::decode(&bytes[..cut]).is_err());
        }
        assert_eq!(message_kind(&Ask.encode()), Some(MessageKind::Ask));
    }

    #[test]
    fn a_list_of_servers_leaves_out_notes_and_repeats() {
        let text = "# Friends\nws://a:7777 Ann's\n\n  ws://b:1\nws://a:7777\n";
        assert_eq!(parse_servers(text), ["ws://a:7777", "ws://b:1"]);
    }
}
