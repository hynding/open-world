//! What a server tells a player of the mods in its world.
//!
//! A mod's script, items and rules stay on the server, which acts by them.
//! What a client cannot do without is what to draw and where: the models and
//! their places, and how high the ground is under each, which the server
//! finds out as players come near.
//!
//! The message comes from a stranger's server. A client reads it by the same
//! limits as a mod's file, and takes all of it or nothing.

use ow_mods::{MOST_MODS, MOST_PLACES, MOST_STANDING, Things, Version, fit_to_show};
use ow_wire::{ByteReader, ByteWriter, WireError};
use std::fmt;

/// The first bytes of a [`Modded`].
pub const MODDED_MAGIC: [u8; 4] = *b"OWMO";
/// The version of the message this build writes and reads.
pub const MODDED_FORMAT_VERSION: u32 = 1;

/// The lowest and the highest ground there may be, in metres above the
/// ellipsoid.
const GROUND_M: std::ops::RangeInclusive<f64> = -12_000.0..=12_000.0;

/// One mod of a server's world, as far as its players are told.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModShown {
    /// Its identifier.
    pub id: String,
    /// Its title.
    pub title: String,
    /// Its version.
    pub version: Version,
    /// The lines of its models and places.
    pub things_text: String,
    /// What those lines say.
    pub things: Things,
}

/// What a server tells of its mods.
#[derive(Debug, Clone, PartialEq)]
pub enum Modded {
    /// The mods there are, in the order they are laid over the world. Sent
    /// once to each player who comes in.
    World(Vec<ModShown>),
    /// How high the feet of some places are, in metres above the ellipsoid.
    /// A place is numbered as it comes in the world's list, counting through
    /// all mods.
    Feet(Vec<(u32, f64)>),
}

/// Why a [`Modded`] could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModdedError {
    /// The bytes are not such a message.
    Wire(WireError),
    /// It holds something no mod may have.
    NotAllowed,
}

impl From<WireError> for ModdedError {
    fn from(error: WireError) -> Self {
        Self::Wire(error)
    }
}

impl fmt::Display for ModdedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wire(error) => write!(f, "{error}"),
            Self::NotAllowed => f.write_str("the server's mods hold something no mod may have"),
        }
    }
}

impl std::error::Error for ModdedError {}

impl Modded {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in MODDED_MAGIC {
            w.u8(byte);
        }
        w.varint(u64::from(MODDED_FORMAT_VERSION));
        match self {
            Self::World(mods) => {
                w.u8(0);
                w.varint(mods.len() as u64);
                for it in mods {
                    w.string(&it.id);
                    w.string(&it.title);
                    w.u16(it.version.0);
                    w.u16(it.version.1);
                    w.u16(it.version.2);
                    w.string(&it.things_text);
                }
            }
            Self::Feet(feet) => {
                w.u8(1);
                w.varint(feet.len() as u64);
                for (place, height_m) in feet {
                    w.varint(u64::from(*place));
                    w.f64(*height_m);
                }
            }
        }
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed or past the limits
    /// of a mod.
    pub fn decode(bytes: &[u8]) -> Result<Self, ModdedError> {
        let mut r = ByteReader::new(bytes);
        for expected in MODDED_MAGIC {
            if r.u8()? != expected {
                return Err(WireError::WrongMagic.into());
            }
        }
        let version = r.varint()?;
        if version != u64::from(MODDED_FORMAT_VERSION) {
            return Err(
                WireError::UnsupportedVersion(version.min(u64::from(u32::MAX)) as u32).into(),
            );
        }
        match r.u8()? {
            0 => {
                let count = r.count(9)?;
                if count > MOST_MODS {
                    return Err(ModdedError::NotAllowed);
                }
                let mut mods = Vec::with_capacity(count);
                let mut standing = 0;
                for _ in 0..count {
                    let id = r.string()?.to_owned();
                    let title = r.string()?.to_owned();
                    let version = Version(r.u16()?, r.u16()?, r.u16()?);
                    let things_text = r.string()?.to_owned();
                    let things =
                        Things::parse(&things_text).map_err(|_| ModdedError::NotAllowed)?;
                    standing += things.standing();
                    if !fit_to_show(&id, &title) || standing > MOST_STANDING {
                        return Err(ModdedError::NotAllowed);
                    }
                    mods.push(ModShown {
                        id,
                        title,
                        version,
                        things_text,
                        things,
                    });
                }
                Ok(Self::World(mods))
            }
            1 => {
                let count = r.count(9)?;
                let most = MOST_MODS * MOST_PLACES;
                if count > most {
                    return Err(ModdedError::NotAllowed);
                }
                let mut feet = Vec::with_capacity(count);
                for _ in 0..count {
                    let place = r.varint()?;
                    let height_m = r.f64()?;
                    if place >= most as u64 || !GROUND_M.contains(&height_m) {
                        return Err(ModdedError::NotAllowed);
                    }
                    feet.push((place as u32, height_m));
                }
                Ok(Self::Feet(feet))
            }
            _ => Err(ModdedError::NotAllowed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const THINGS: &str = "\
model a
piece box 0 0 0 1 1 1 0 0 0
end model
place p a 34 -118 0
";

    fn shown(title: &str, things_text: &str) -> ModShown {
        ModShown {
            id: "a".to_owned(),
            title: title.to_owned(),
            version: Version(1, 2, 3),
            things_text: things_text.to_owned(),
            things: Things::parse(things_text).unwrap_or_default(),
        }
    }

    #[test]
    fn both_messages_survive_the_trip() {
        for message in [
            Modded::World(vec![shown("A", THINGS), shown("B", "")]),
            Modded::World(Vec::new()),
            Modded::Feet(vec![(3, 41.5), (0, -30.0)]),
        ] {
            let bytes = message.encode();
            assert_eq!(Modded::decode(&bytes).unwrap(), message);
            for cut in 0..bytes.len() {
                assert!(Modded::decode(&bytes[..cut]).is_err());
            }
        }
    }

    #[test]
    fn a_server_can_send_no_more_than_a_mod_may_have() {
        let crowd = {
            let mut text = "model a\n".to_owned();
            text.push_str(&"piece box 0 0 0 1 1 1 0 0 0\n".repeat(500));
            text.push_str("end model\n");
            for place in 0..12 {
                text.push_str(&format!("place p{place} a 34 -118 0\n"));
            }
            text
        };
        for bad in [
            Modded::World(vec![shown("A", "model a\npiece box 0 0 0 1 1 9e9 0 0 0")]),
            Modded::World(vec![shown("A\u{202e}", THINGS)]),
            Modded::World(vec![shown("A", THINGS); MOST_MODS + 1]),
            Modded::World(vec![shown("A", &crowd), shown("B", &crowd)]),
            Modded::Feet(vec![(0, f64::NAN)]),
            Modded::Feet(vec![(1 << 20, 0.0)]),
        ] {
            assert!(Modded::decode(&bad.encode()).is_err());
        }
    }
}
