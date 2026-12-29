//! Friends in one session: who is together, where each of them is, and what they
//! ask the server for.
//!
//! Where a player is goes to nobody but the members of the group they are in by
//! their own choice, and to those only while they do not hide it. Everything here
//! is sent reliably and in order.

use crate::lobby::{begin, clean_name, open};
use crate::{NetId, PlayerActivity};
use ow_wire::{ByteReader, ByteWriter, WireError};
use std::f64::consts::{FRAC_PI_2, PI};

/// The first bytes of a [`GroupNews`].
pub const GROUP_MAGIC: [u8; 4] = *b"OWGN";
/// The first bytes of a [`GroupAsk`].
pub const GROUP_ASK_MAGIC: [u8; 4] = *b"OWGA";

/// The most members, marks or invitations one message tells of.
pub const MAX_GROUP: usize = 64;
/// The letters of an invitation: those that are not taken for another.
const LETTERS: &[u8; 32] = b"abcdefghjkmnpqrstuvwxyz23456789z";
/// How many letters an invitation has: 75 bits and more.
pub const INVITATION_LETTERS: usize = 16;

/// The invitation that a number nobody can guess stands for. The same number
/// always gives the same one.
pub fn invitation_of(number: u128) -> String {
    // The last of the 32 letters is there twice, so that five bits give one.
    (0..INVITATION_LETTERS)
        .map(|place| {
            let five = (number >> (place * 5)) as usize & 31;
            char::from(LETTERS.get(five).copied().unwrap_or(b'a'))
        })
        .collect()
}

/// An invitation as someone gave it, made fit to compare: `None` when it cannot be
/// one.
pub fn clean_invitation(text: &str) -> Option<String> {
    let text = text.trim().to_ascii_lowercase();
    (text.len() == INVITATION_LETTERS && text.bytes().all(|letter| LETTERS.contains(&letter)))
        .then_some(text)
}

/// A place on the map, as it is told to a group.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroupPlace {
    /// Latitude, in radians.
    pub latitude_rad: f64,
    /// Longitude, in radians.
    pub longitude_rad: f64,
    /// Height above the ellipsoid, in metres.
    pub height_m: f32,
}

impl GroupPlace {
    fn write(&self, w: &mut ByteWriter) {
        w.f64(self.latitude_rad);
        w.f64(self.longitude_rad);
        w.f32(self.height_m);
    }

    fn read(r: &mut ByteReader<'_>) -> Result<Option<Self>, WireError> {
        let place = Self {
            latitude_rad: r.f64()?,
            longitude_rad: r.f64()?,
            height_m: r.f32()?,
        };
        let is_on_earth = (-FRAC_PI_2..=FRAC_PI_2).contains(&place.latitude_rad)
            && (-PI..=PI).contains(&place.longitude_rad)
            && (-20_000.0..=1.0e6).contains(&place.height_m);
        Ok(is_on_earth.then_some(place))
    }
}

/// One of the others in a player's group.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupMember {
    /// The name they go by.
    pub name: String,
    /// The entity that is their player, once they have one.
    pub figure: Option<NetId>,
    /// Where they are and what they are doing, unless they hide it or have yet to
    /// be put into the world.
    pub at: Option<(GroupPlace, PlayerActivity)>,
}

/// A place one member of a group marked for the others.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupMark {
    /// The name of whoever marked it.
    pub by: String,
    /// Where it is.
    pub at: GroupPlace,
}

/// What the server tells a player of their group, when it changes.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GroupNews {
    /// The player's own invitation: whoever comes with it is in their group. Empty
    /// where the server gives none out.
    pub invitation: String,
    /// Whether the others are not told where the player is.
    pub hides: bool,
    /// The others in the group.
    pub members: Vec<GroupMember>,
    /// What members marked, the player's own mark among it.
    pub marks: Vec<GroupMark>,
    /// The names of the players who have asked this one into their group.
    pub asked_by: Vec<String>,
}

impl GroupNews {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = begin(GROUP_MAGIC);
        w.string(&self.invitation);
        w.bool(self.hides);
        w.varint(self.members.len().min(MAX_GROUP) as u64);
        for member in self.members.iter().take(MAX_GROUP) {
            w.string(&member.name);
            // Identifiers start at 1, so 0 is free to mean none.
            w.varint(member.figure.map_or(0, |id| id.0));
            w.bool(member.at.is_some());
            if let Some((place, activity)) = &member.at {
                place.write(&mut w);
                w.u8(activity.number());
            }
        }
        w.varint(self.marks.len().min(MAX_GROUP) as u64);
        for mark in self.marks.iter().take(MAX_GROUP) {
            w.string(&mark.by);
            mark.at.write(&mut w);
        }
        w.varint(self.asked_by.len().min(MAX_GROUP) as u64);
        for name in self.asked_by.iter().take(MAX_GROUP) {
            w.string(name);
        }
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed. A place that is not on
    /// the Earth is none.
    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        let mut r = open(bytes, GROUP_MAGIC)?;
        let mut news = Self {
            invitation: r.string()?.to_owned(),
            hides: r.bool()?,
            ..Self::default()
        };
        for _ in 0..counted(&mut r)? {
            let name = r.string()?.to_owned();
            let figure = r.varint()?;
            let at = if r.bool()? {
                let place = GroupPlace::read(&mut r)?;
                let code = r.u8()?;
                let activity =
                    PlayerActivity::from_number(code).ok_or(WireError::UnknownTag(code))?;
                place.map(|place| (place, activity))
            } else {
                None
            };
            news.members.push(GroupMember {
                name,
                figure: (figure != 0).then_some(NetId(figure)),
                at,
            });
        }
        for _ in 0..counted(&mut r)? {
            let by = r.string()?.to_owned();
            if let Some(at) = GroupPlace::read(&mut r)? {
                news.marks.push(GroupMark { by, at });
            }
        }
        for _ in 0..counted(&mut r)? {
            news.asked_by.push(r.string()?.to_owned());
        }
        Ok(news)
    }
}

fn counted(r: &mut ByteReader<'_>) -> Result<usize, WireError> {
    let count = r.count(1)?;
    if count > MAX_GROUP {
        return Err(WireError::BlockTooLarge(count as u64));
    }
    Ok(count)
}

/// What a player asks of the server about their group.
#[derive(Debug, Clone, PartialEq)]
pub enum GroupAsk {
    /// Ask the player of this name, who is in the session, into the group.
    Invite(String),
    /// Go into the group of the player of this name, who asked this one.
    Join(String),
    /// Leave the group. The player's invitation is good for nothing from then on.
    Leave,
    /// Make the player's invitation good for nothing and give them another.
    Renew,
    /// Tell the others where the player is no more, or again.
    Hide(bool),
    /// Mark a place for the group, in place of the one marked before, or take the
    /// mark away.
    Mark(Option<GroupPlace>),
    /// Take the player to the member of this name.
    GoTo(String),
}

impl GroupAsk {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = begin(GROUP_ASK_MAGIC);
        match self {
            Self::Invite(name) => {
                w.u8(1);
                w.string(name);
            }
            Self::Join(name) => {
                w.u8(2);
                w.string(name);
            }
            Self::Leave => w.u8(3),
            Self::Renew => w.u8(4),
            Self::Hide(hides) => {
                w.u8(5);
                w.bool(*hides);
            }
            Self::Mark(place) => {
                w.u8(6);
                w.bool(place.is_some());
                if let Some(place) = place {
                    place.write(&mut w);
                }
            }
            Self::GoTo(name) => {
                w.u8(7);
                w.string(name);
            }
        }
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed. `None` for a name or a
    /// place that cannot be one.
    pub fn decode(bytes: &[u8]) -> Result<Option<Self>, WireError> {
        let mut r = open(bytes, GROUP_ASK_MAGIC)?;
        let code = r.u8()?;
        Ok(match code {
            1 => clean_name(r.string()?).map(Self::Invite),
            2 => clean_name(r.string()?).map(Self::Join),
            3 => Some(Self::Leave),
            4 => Some(Self::Renew),
            5 => Some(Self::Hide(r.bool()?)),
            6 if r.bool()? => GroupPlace::read(&mut r)?.map(|place| Self::Mark(Some(place))),
            6 => Some(Self::Mark(None)),
            7 => clean_name(r.string()?).map(Self::GoTo),
            _ => return Err(WireError::UnknownTag(code)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MessageKind, message_kind};

    const PIER: GroupPlace = GroupPlace {
        latitude_rad: 0.593_6,
        longitude_rad: -2.068,
        height_m: 5.5,
    };

    #[test]
    fn what_a_group_is_told_survives_the_wire() {
        let news = GroupNews {
            invitation: invitation_of(7),
            hides: true,
            members: vec![
                GroupMember {
                    name: "Ann".to_owned(),
                    figure: Some(NetId(9)),
                    at: Some((PIER, PlayerActivity::Driving)),
                },
                GroupMember {
                    name: "Bo".to_owned(),
                    figure: None,
                    at: None,
                },
            ],
            marks: vec![GroupMark {
                by: "Ann".to_owned(),
                at: PIER,
            }],
            asked_by: vec!["Cy".to_owned()],
        };
        let bytes = news.encode();
        assert_eq!(message_kind(&bytes), Some(MessageKind::Group));
        assert_eq!(GroupNews::decode(&bytes), Ok(news));
        for cut in 0..bytes.len() {
            assert!(GroupNews::decode(&bytes[..cut]).is_err());
        }
    }

    #[test]
    fn what_is_asked_survives_the_wire() {
        for ask in [
            GroupAsk::Invite("Ann".to_owned()),
            GroupAsk::Join("Bo".to_owned()),
            GroupAsk::Leave,
            GroupAsk::Renew,
            GroupAsk::Hide(true),
            GroupAsk::Mark(Some(PIER)),
            GroupAsk::Mark(None),
            GroupAsk::GoTo("Cy".to_owned()),
        ] {
            let bytes = ask.encode();
            assert_eq!(message_kind(&bytes), Some(MessageKind::GroupAsk));
            assert_eq!(GroupAsk::decode(&bytes), Ok(Some(ask)));
            for cut in 0..bytes.len() {
                assert!(GroupAsk::decode(&bytes[..cut]).is_err());
            }
        }
    }

    #[test]
    fn a_place_off_the_earth_is_none() {
        for wild in [
            GroupPlace {
                latitude_rad: 9.0,
                ..PIER
            },
            GroupPlace {
                longitude_rad: f64::NAN,
                ..PIER
            },
            GroupPlace {
                height_m: f32::INFINITY,
                ..PIER
            },
        ] {
            assert_eq!(
                GroupAsk::decode(&GroupAsk::Mark(Some(wild)).encode()),
                Ok(None)
            );
        }
    }

    #[test]
    fn invitations_differ_and_are_known_however_they_are_typed() {
        let one = invitation_of(0x1234_5678_9abc_def0_1122_3344);
        assert_eq!(one.len(), INVITATION_LETTERS);
        assert_ne!(one, invitation_of(0x1234_5678_9abc_def0_1122_3345));
        assert_eq!(
            clean_invitation(&format!(" {} ", one.to_uppercase())),
            Some(one)
        );
        for not_one in ["", "abc", "abcdefghjkmnpqr!", "abcdefghjkmnpqr1"] {
            assert_eq!(clean_invitation(not_one), None);
        }
    }
}
