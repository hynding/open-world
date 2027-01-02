//! Joining a session, the list of who is in it, and talk.
//!
//! A client across a network says [`Hello`] before anything else. The
//! server answers [`Welcome`] or [`Refusal`]. Members are sent the
//! [`Roster`] when it changes and [`Chat`] when someone speaks. All of
//! these are sent reliably and in order.

use crate::NetId;
use ow_wire::{ByteReader, ByteWriter, WireError};

/// The version of these messages' wire format.
pub const LOBBY_FORMAT_VERSION: u32 = 24;
/// The four bytes a [`Hello`] begins with.
pub const HELLO_MAGIC: [u8; 4] = *b"OWHI";
/// The four bytes a [`Welcome`] begins with.
pub const WELCOME_MAGIC: [u8; 4] = *b"OWWE";
/// The four bytes a [`Refusal`] begins with.
pub const REFUSAL_MAGIC: [u8; 4] = *b"OWNO";
/// The four bytes a [`Chat`] begins with.
pub const CHAT_MAGIC: [u8; 4] = *b"OWCH";
/// The four bytes a [`Roster`] begins with.
pub const ROSTER_MAGIC: [u8; 4] = *b"OWRO";

/// The longest name a player may go by, in characters.
pub const MAX_NAME_CHARS: usize = 24;
/// The longest thing that can be said at once, in characters.
pub const MAX_CHAT_CHARS: usize = 200;

pub(crate) fn begin(magic: [u8; 4]) -> ByteWriter {
    let mut w = ByteWriter::new();
    for byte in magic {
        w.u8(byte);
    }
    w.varint(u64::from(LOBBY_FORMAT_VERSION));
    w
}

pub(crate) fn open<'a>(bytes: &'a [u8], magic: [u8; 4]) -> Result<ByteReader<'a>, WireError> {
    let mut r = ByteReader::new(bytes);
    for expected in magic {
        if r.u8()? != expected {
            return Err(WireError::WrongMagic);
        }
    }
    let version = r.varint()?;
    if version != u64::from(LOBBY_FORMAT_VERSION) {
        return Err(WireError::UnsupportedVersion(
            version.min(u64::from(u32::MAX)) as u32,
        ));
    }
    Ok(r)
}

/// A name made fit to show: trimmed, without control characters, and
/// no longer than [`MAX_NAME_CHARS`]. `None` when nothing is left.
pub fn clean_name(name: &str) -> Option<String> {
    let cleaned: String = name
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_NAME_CHARS)
        .collect();
    let cleaned = cleaned.trim().to_owned();
    (!cleaned.is_empty()).then_some(cleaned)
}

/// Something said, made fit to show: one line, no longer than
/// [`MAX_CHAT_CHARS`]. `None` when nothing is left.
pub fn clean_chat(text: &str) -> Option<String> {
    let cleaned: String = text
        .trim()
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(MAX_CHAT_CHARS)
        .collect();
    let cleaned = cleaned.trim().to_owned();
    (!cleaned.is_empty()).then_some(cleaned)
}

/// What a client says first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hello {
    /// The version of the play messages the client speaks.
    pub play_version: u32,
    /// The name the player wants to go by.
    pub name: String,
    /// A private number kept on the player's device. A player who comes
    /// back with the same one is the same player.
    pub token: u64,
    /// Whether another server of the same map sent the client here, so
    /// that this one should have been told of the player.
    pub handed: bool,
    /// The invitation the player comes with, or empty.
    pub invitation: String,
    /// Whether the player only wants to watch others play.
    pub watches: bool,
}

impl Hello {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = begin(HELLO_MAGIC);
        w.varint(u64::from(self.play_version));
        w.string(&self.name);
        w.u64(self.token);
        w.bool(self.handed);
        w.string(&self.invitation);
        w.bool(self.watches);
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = open(bytes, HELLO_MAGIC)?;
        Ok(Self {
            play_version: r.varint()?.min(u64::from(u32::MAX)) as u32,
            name: r.string()?.to_owned(),
            token: r.u64()?,
            handed: r.bool()?,
            invitation: r.string()?.to_owned(),
            watches: r.bool()?,
        })
    }
}

/// Where a server starts its players.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StartPlace {
    /// Latitude, in radians.
    pub latitude_rad: f64,
    /// Longitude, in radians.
    pub longitude_rad: f64,
    /// The compass heading players face, in radians clockwise from north.
    pub heading_rad: f64,
}

/// The server's yes.
#[derive(Debug, Clone, PartialEq)]
pub struct Welcome {
    /// The name the player goes by here, which may be the one asked
    /// for with a number added.
    pub name: String,
    /// What the server calls itself.
    pub server_name: String,
    /// How many players the session holds.
    pub max_players: u32,
    /// Whether the player was here a short while ago and has been put
    /// back where they were.
    pub back: bool,
    /// Where players start here, if the server has one place for it.
    pub start: Option<StartPlace>,
    /// Every rule in force here, as the text of a rule file. Empty when
    /// the server does not say.
    pub rules: String,
}

impl Welcome {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = begin(WELCOME_MAGIC);
        w.string(&self.name);
        w.string(&self.server_name);
        w.varint(u64::from(self.max_players));
        w.bool(self.back);
        w.bool(self.start.is_some());
        if let Some(start) = &self.start {
            w.f64(start.latitude_rad);
            w.f64(start.longitude_rad);
            w.f64(start.heading_rad);
        }
        w.string(&self.rules);
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = open(bytes, WELCOME_MAGIC)?;
        Ok(Self {
            name: r.string()?.to_owned(),
            server_name: r.string()?.to_owned(),
            max_players: r.varint()?.min(u64::from(u32::MAX)) as u32,
            back: r.bool()?,
            start: if r.bool()? {
                Some(StartPlace {
                    latitude_rad: r.f64()?,
                    longitude_rad: r.f64()?,
                    heading_rad: r.f64()?,
                })
            } else {
                None
            },
            rules: r.string()?.to_owned(),
        })
    }
}

/// Why the server said no, or put someone out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusalReason {
    /// The client speaks another version of the play messages.
    WrongVersion,
    /// The session is full.
    Full,
    /// The player is banned from this server.
    Banned,
    /// The player was put out by whoever runs the server.
    Kicked,
    /// The name asked for cannot be used.
    BadName,
    /// Only invited players may come in, and the player has no invitation that is
    /// good here.
    Uninvited,
}

impl RefusalReason {
    const ALL: [Self; 6] = [
        Self::WrongVersion,
        Self::Full,
        Self::Banned,
        Self::Kicked,
        Self::BadName,
        Self::Uninvited,
    ];
}

/// The server's no.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// Why.
    pub reason: RefusalReason,
    /// Words for the player, such as the version the server speaks.
    pub words: String,
}

impl Refusal {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = begin(REFUSAL_MAGIC);
        w.u8(RefusalReason::ALL
            .iter()
            .position(|reason| *reason == self.reason)
            .unwrap_or(0) as u8);
        w.string(&self.words);
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = open(bytes, REFUSAL_MAGIC)?;
        let code = r.u8()?;
        let reason = *RefusalReason::ALL
            .get(usize::from(code))
            .ok_or(WireError::UnknownTag(code))?;
        Ok(Self {
            reason,
            words: r.string()?.to_owned(),
        })
    }
}

/// Something said. From a client, `from` is empty and the server fills
/// it in; from the server with `from` empty, the server itself speaks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chat {
    /// Who said it.
    pub from: String,
    /// What was said.
    pub text: String,
    /// Whether only the speaker's group hears it.
    pub to_group: bool,
}

impl Chat {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = begin(CHAT_MAGIC);
        w.string(&self.from);
        w.string(&self.text);
        w.bool(self.to_group);
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = open(bytes, CHAT_MAGIC)?;
        Ok(Self {
            from: r.string()?.to_owned(),
            text: r.string()?.to_owned(),
            to_group: r.bool()?,
        })
    }
}

/// Who is in the session.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Roster {
    /// Each member's name and, once they have one, the entity that is
    /// their player.
    pub members: Vec<(String, Option<NetId>)>,
    /// Players of neighbouring servers who can be seen over an edge:
    /// each one's name, the server they are on, and the entity they are
    /// shown as here. They are not members of this session.
    pub across: Vec<(String, String, NetId)>,
}

impl Roster {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = begin(ROSTER_MAGIC);
        w.varint(self.members.len() as u64);
        for (name, figure) in &self.members {
            w.string(name);
            // Identifiers start at 1, so 0 is free to mean none.
            w.varint(figure.map_or(0, |id| id.0));
        }
        w.varint(self.across.len() as u64);
        for (name, server, figure) in &self.across {
            w.string(name);
            w.string(server);
            w.varint(figure.0);
        }
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = open(bytes, ROSTER_MAGIC)?;
        let count = r.count(2)?;
        let mut members = Vec::with_capacity(count);
        for _ in 0..count {
            let name = r.string()?.to_owned();
            let figure = r.varint()?;
            members.push((name, (figure != 0).then_some(NetId(figure))));
        }
        let count = r.count(3)?;
        let mut across = Vec::with_capacity(count);
        for _ in 0..count {
            let name = r.string()?.to_owned();
            let server = r.string()?.to_owned();
            across.push((name, server, NetId(r.varint()?)));
        }
        Ok(Self { members, across })
    }

    /// The name of the player shown as `figure`: a member of this
    /// session, or someone seen on a neighbouring server.
    pub fn name_of(&self, figure: NetId) -> Option<&str> {
        self.members
            .iter()
            .find(|(_, id)| *id == Some(figure))
            .map(|(name, _)| name.as_str())
            .or_else(|| {
                self.across
                    .iter()
                    .find(|(_, _, id)| *id == figure)
                    .map(|(name, _, _)| name.as_str())
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_message_round_trips_and_rejects_being_cut_short() {
        let hello = Hello {
            play_version: 8,
            name: "Ada".to_owned(),
            token: 0xDEAD_BEEF_0123_4567,
            handed: true,
            invitation: "abcdefghjkmnpqrs".to_owned(),
            watches: true,
        };
        let welcome = Welcome {
            name: "Ada 2".to_owned(),
            server_name: "The bay".to_owned(),
            max_players: 8,
            back: true,
            start: Some(StartPlace {
                latitude_rad: 0.59,
                longitude_rad: -2.07,
                heading_rad: 0.8,
            }),
            rules: "character.run_speed_m_s 5\n".to_owned(),
        };
        let refusal = Refusal {
            reason: RefusalReason::Kicked,
            words: "Goodbye.".to_owned(),
        };
        let chat = Chat {
            from: "Ada".to_owned(),
            text: "Race you to the pier.".to_owned(),
            to_group: true,
        };
        let roster = Roster {
            members: vec![("Ada".to_owned(), Some(NetId(7))), ("Bo".to_owned(), None)],
            across: vec![("Cy".to_owned(), "East".to_owned(), NetId(9))],
        };
        assert_eq!(Hello::decode(&hello.encode()).unwrap(), hello);
        assert_eq!(Welcome::decode(&welcome.encode()).unwrap(), welcome);
        assert_eq!(Refusal::decode(&refusal.encode()).unwrap(), refusal);
        assert_eq!(Chat::decode(&chat.encode()).unwrap(), chat);
        assert_eq!(Roster::decode(&roster.encode()).unwrap(), roster);
        assert_eq!(roster.name_of(NetId(7)), Some("Ada"));
        for bytes in [
            hello.encode(),
            welcome.encode(),
            refusal.encode(),
            chat.encode(),
            roster.encode(),
        ] {
            for len in 0..bytes.len() {
                let cut = &bytes[..len];
                assert!(Hello::decode(cut).is_err());
                assert!(Welcome::decode(cut).is_err());
                assert!(Refusal::decode(cut).is_err());
                assert!(Chat::decode(cut).is_err());
                assert!(Roster::decode(cut).is_err());
            }
        }
        assert!(Hello::decode(&chat.encode()).is_err());
    }

    #[test]
    fn names_and_talk_are_made_fit_to_show() {
        assert_eq!(clean_name("  Ada\n"), Some("Ada".to_owned()));
        assert_eq!(clean_name(" \t "), None);
        assert_eq!(
            clean_name(&"x".repeat(100)).map(|name| name.chars().count()),
            Some(MAX_NAME_CHARS)
        );
        assert_eq!(clean_chat("hi\nthere"), Some("hi there".to_owned()));
        assert_eq!(clean_chat(""), None);
        assert_eq!(
            clean_chat(&"y".repeat(1_000)).map(|text| text.chars().count()),
            Some(MAX_CHAT_CHARS)
        );
    }
}
