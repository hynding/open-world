//! What a server tells a player of the mods in its world.
//!
//! A mod's script, items and rules stay on the server, which acts by them.
//! What a client cannot do without is what to draw and where: the models and
//! their places, and how high the ground is under each, which the server
//! finds out as players come near. Of the files a mod brings it is told how
//! large each is and its digest, and it asks for those it has not had from
//! anywhere yet, a part at a time, with a [`ModAsk`].
//!
//! Places that players put up while the world runs, those of a
//! [`crate::PlaceList`], come one by one, each whole when it changes.
//!
//! The message comes from a stranger's server. A client reads it by the same
//! limits as a mod's file, and takes all of it or nothing.

use crate::lobby::MAX_NAME_CHARS;
use crate::places::{MOST_PUT_BYTES, MOST_PUT_UP};
use ow_mods::{
    FileDigest, HEARD_M, MOST_FILE_BYTES, MOST_FILES, MOST_MOD_FILE_BYTES, MOST_MODS, MOST_PLACES,
    MOST_STANDING, MOST_WORLD_FILE_BYTES, Things, Version, fit_to_show,
};
use ow_wire::{ByteReader, ByteWriter, WireError};
use std::fmt;

/// The first bytes of a [`Modded`].
pub const MODDED_MAGIC: [u8; 4] = *b"OWMO";
/// The version of the message this build writes and reads.
pub const MODDED_FORMAT_VERSION: u32 = 3;
/// The first bytes of a [`ModAsk`].
pub const MOD_ASK_MAGIC: [u8; 4] = *b"OWMA";
/// The version of that message this build writes and reads.
pub const MOD_ASK_FORMAT_VERSION: u32 = 1;
/// How much of a file comes in one part, in bytes. The last part of a file is
/// shorter.
pub const FILE_PART_BYTES: usize = 8 * 1024;
/// The most files there are in a world.
pub const MOST_WORLD_FILES: usize = MOST_MODS * MOST_FILES;

/// The longest thing the server says about places, in bytes.
const MOST_SAID_BYTES: usize = 300;
/// The lowest and the highest ground there may be, in metres above the
/// ellipsoid.
const GROUND_M: std::ops::RangeInclusive<f64> = -12_000.0..=12_000.0;

/// A file of a mod, as players are told of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FileShown {
    /// How large it is, in bytes.
    pub bytes: u32,
    /// What it is known by.
    pub digest: FileDigest,
}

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
    /// The files those lines name, in their order.
    pub files: Vec<FileShown>,
}

/// A place that a player put up, as players are told of it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PutUp {
    /// The number it goes by, from 1.
    pub number: u32,
    /// The name of whoever put it up.
    pub by: String,
    /// Whether the player who is told may take it down.
    pub own: bool,
    /// What there is to draw. It brings no files.
    pub shown: ModShown,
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
    /// A part of a file that was asked for. A file is numbered as it comes in
    /// the world's list, counting through all mods.
    Part {
        /// Which file.
        file: u32,
        /// Which part of it, counted from 0.
        part: u32,
        /// What is there, [`FILE_PART_BYTES`] of it but at the end.
        bytes: Vec<u8>,
    },
    /// A script has a sound played, once.
    Sound {
        /// Which file.
        file: u32,
        /// The number of the place it comes from, or `None` for one that is
        /// heard as if at the ear.
        place: Option<u32>,
        /// How far off it is heard, in metres.
        within_m: f32,
    },
    /// A place that a player put up, new or changed. What was known of the
    /// one of the same number, its feet too, is past.
    Put(Box<PutUp>),
    /// The place of this number is not up any more.
    Down(u32),
    /// How high the feet of things of a place that is up are, as in
    /// [`Modded::Feet`], numbered as they come in that place.
    PutFeet {
        /// The number of the place.
        number: u32,
        /// Which thing, and how high its foot is in metres.
        feet: Vec<(u32, f64)>,
    },
    /// What came of something the player asked with a [`crate::PlaceAsk`],
    /// in words.
    Said(String),
}

/// What a client asks for: a part of a file of the world's mods.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct ModAsk {
    /// Which file, as in [`Modded::Part`].
    pub file: u32,
    /// Which part of it, counted from 0.
    pub part: u32,
}

impl ModAsk {
    /// Encodes the message to bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut w = ByteWriter::new();
        for byte in MOD_ASK_MAGIC {
            w.u8(byte);
        }
        w.varint(u64::from(MOD_ASK_FORMAT_VERSION));
        w.varint(u64::from(self.file));
        w.varint(u64::from(self.part));
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed or a part that no
    /// file can have.
    pub fn decode(bytes: &[u8]) -> Result<Self, ModdedError> {
        let mut r = ByteReader::new(bytes);
        begins(&mut r, MOD_ASK_MAGIC, MOD_ASK_FORMAT_VERSION)?;
        Ok(Self {
            file: file_number(&mut r)?,
            part: part_number(&mut r)?,
        })
    }
}

/// Reads the first bytes and the version of a message.
fn begins(r: &mut ByteReader<'_>, magic: [u8; 4], format: u32) -> Result<(), WireError> {
    for expected in magic {
        if r.u8()? != expected {
            return Err(WireError::WrongMagic);
        }
    }
    let version = r.varint()?;
    if version != u64::from(format) {
        return Err(WireError::UnsupportedVersion(
            version.min(u64::from(u32::MAX)) as u32,
        ));
    }
    Ok(())
}

fn below(r: &mut ByteReader<'_>, most: usize) -> Result<u32, ModdedError> {
    let number = r.varint()?;
    if number >= most as u64 {
        return Err(ModdedError::NotAllowed);
    }
    Ok(number as u32)
}

fn file_number(r: &mut ByteReader<'_>) -> Result<u32, ModdedError> {
    below(r, MOST_WORLD_FILES)
}

fn part_number(r: &mut ByteReader<'_>) -> Result<u32, ModdedError> {
    below(r, MOST_FILE_BYTES.div_ceil(FILE_PART_BYTES))
}

/// Reads what is told of the files of one mod, which are to be as many as its
/// lines name and no more than one may have.
fn files(r: &mut ByteReader<'_>, things: &Things) -> Result<Vec<FileShown>, ModdedError> {
    let mut files = Vec::with_capacity(things.files.len());
    let mut all_bytes = 0;
    for _ in &things.files {
        let bytes = r.u32()?;
        let mut digest = [0; 32];
        for byte in &mut digest {
            *byte = r.u8()?;
        }
        all_bytes += bytes as usize;
        if bytes == 0 || bytes as usize > MOST_FILE_BYTES || all_bytes > MOST_MOD_FILE_BYTES {
            return Err(ModdedError::NotAllowed);
        }
        files.push(FileShown {
            bytes,
            digest: FileDigest(digest),
        });
    }
    Ok(files)
}

fn number_up(r: &mut ByteReader<'_>) -> Result<u32, ModdedError> {
    below(r, MOST_PUT_UP + 1)
}

fn write_mod(w: &mut ByteWriter, it: &ModShown) {
    w.string(&it.id);
    w.string(&it.title);
    w.u16(it.version.0);
    w.u16(it.version.1);
    w.u16(it.version.2);
    w.string(&it.things_text);
    for file in &it.files {
        w.u32(file.bytes);
        for byte in file.digest.0 {
            w.u8(byte);
        }
    }
}

fn read_mod(r: &mut ByteReader<'_>) -> Result<ModShown, ModdedError> {
    let id = r.string()?.to_owned();
    let title = r.string()?.to_owned();
    let version = Version(r.u16()?, r.u16()?, r.u16()?);
    let things_text = r.string()?.to_owned();
    let things = Things::parse(&things_text).map_err(|_| ModdedError::NotAllowed)?;
    let files = files(r, &things)?;
    if !fit_to_show(&id, &title) {
        return Err(ModdedError::NotAllowed);
    }
    Ok(ModShown {
        id,
        title,
        version,
        things_text,
        things,
        files,
    })
}

fn write_feet(w: &mut ByteWriter, feet: &[(u32, f64)]) {
    w.varint(feet.len() as u64);
    for (place, height_m) in feet {
        w.varint(u64::from(*place));
        w.f64(*height_m);
    }
}

fn read_feet(r: &mut ByteReader<'_>, most: usize) -> Result<Vec<(u32, f64)>, ModdedError> {
    let count = r.count(9)?;
    if count > most {
        return Err(ModdedError::NotAllowed);
    }
    let mut feet = Vec::with_capacity(count);
    for _ in 0..count {
        let place = below(r, most)?;
        let height_m = r.f64()?;
        if !GROUND_M.contains(&height_m) {
            return Err(ModdedError::NotAllowed);
        }
        feet.push((place, height_m));
    }
    Ok(feet)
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
                    write_mod(&mut w, it);
                }
            }
            Self::Feet(feet) => {
                w.u8(1);
                write_feet(&mut w, feet);
            }
            Self::Part { file, part, bytes } => {
                w.u8(2);
                w.varint(u64::from(*file));
                w.varint(u64::from(*part));
                w.bytes(bytes);
            }
            Self::Sound {
                file,
                place,
                within_m,
            } => {
                w.u8(3);
                w.varint(u64::from(*file));
                w.varint(place.map_or(0, |place| u64::from(place) + 1));
                w.f32(*within_m);
            }
            Self::Put(it) => {
                w.u8(4);
                w.varint(u64::from(it.number));
                w.string(&it.by);
                w.bool(it.own);
                write_mod(&mut w, &it.shown);
            }
            Self::Down(number) => {
                w.u8(5);
                w.varint(u64::from(*number));
            }
            Self::PutFeet { number, feet } => {
                w.u8(6);
                w.varint(u64::from(*number));
                write_feet(&mut w, feet);
            }
            Self::Said(words) => {
                w.u8(7);
                w.string(words);
            }
        }
        w.into_bytes()
    }

    /// Decodes the message, rejecting anything malformed or past the limits
    /// of a mod.
    pub fn decode(bytes: &[u8]) -> Result<Self, ModdedError> {
        let mut r = ByteReader::new(bytes);
        begins(&mut r, MODDED_MAGIC, MODDED_FORMAT_VERSION)?;
        match r.u8()? {
            0 => {
                let count = r.count(9)?;
                if count > MOST_MODS {
                    return Err(ModdedError::NotAllowed);
                }
                let mut mods = Vec::with_capacity(count);
                let mut standing = 0;
                let mut file_bytes = 0;
                for _ in 0..count {
                    let it = read_mod(&mut r)?;
                    standing += it.things.standing();
                    file_bytes += it.files.iter().map(|it| it.bytes as usize).sum::<usize>();
                    if standing > MOST_STANDING || file_bytes > MOST_WORLD_FILE_BYTES {
                        return Err(ModdedError::NotAllowed);
                    }
                    mods.push(it);
                }
                Ok(Self::World(mods))
            }
            1 => Ok(Self::Feet(read_feet(&mut r, MOST_MODS * MOST_PLACES)?)),
            2 => {
                let (file, part) = (file_number(&mut r)?, part_number(&mut r)?);
                let bytes = r.bytes()?;
                if bytes.is_empty() || bytes.len() > FILE_PART_BYTES {
                    return Err(ModdedError::NotAllowed);
                }
                Ok(Self::Part {
                    file,
                    part,
                    bytes: bytes.to_vec(),
                })
            }
            3 => {
                let file = file_number(&mut r)?;
                let place = below(&mut r, MOST_MODS * MOST_PLACES + 1)?.checked_sub(1);
                let within_m = r.f32()?;
                if !(HEARD_M.0 as f32..=HEARD_M.1 as f32).contains(&within_m) {
                    return Err(ModdedError::NotAllowed);
                }
                Ok(Self::Sound {
                    file,
                    place,
                    within_m,
                })
            }
            4 => {
                let number = number_up(&mut r)?;
                let by = r.string()?.to_owned();
                let own = r.bool()?;
                let shown = read_mod(&mut r)?;
                if by.chars().count() > MAX_NAME_CHARS
                    || shown.things_text.len() > MOST_PUT_BYTES
                    || !shown.files.is_empty()
                {
                    return Err(ModdedError::NotAllowed);
                }
                Ok(Self::Put(Box::new(PutUp {
                    number,
                    by,
                    own,
                    shown,
                })))
            }
            5 => Ok(Self::Down(number_up(&mut r)?)),
            6 => Ok(Self::PutFeet {
                number: number_up(&mut r)?,
                feet: read_feet(&mut r, MOST_PLACES)?,
            }),
            7 => {
                let words = r.string()?;
                if words.len() > MOST_SAID_BYTES {
                    return Err(ModdedError::NotAllowed);
                }
                Ok(Self::Said(words.to_owned()))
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
            files: Vec::new(),
        }
    }

    fn put(number: u32, shown: ModShown) -> PutUp {
        PutUp {
            number,
            by: "Ann".to_owned(),
            own: true,
            shown,
        }
    }

    fn with_files(bytes: [u32; 2]) -> ModShown {
        ModShown {
            files: bytes
                .map(|bytes| FileShown {
                    bytes,
                    digest: FileDigest::of(&bytes.to_le_bytes()),
                })
                .to_vec(),
            ..shown("Files", "file a.png\nfile b.ogg a bell\n")
        }
    }

    #[test]
    fn both_messages_survive_the_trip() {
        for message in [
            Modded::World(vec![shown("A", THINGS), shown("B", "")]),
            Modded::World(Vec::new()),
            Modded::Feet(vec![(3, 41.5), (0, -30.0)]),
            Modded::World(vec![with_files([1, 4_000_000]), shown("A", THINGS)]),
            Modded::Part {
                file: 3,
                part: 511,
                bytes: vec![7; FILE_PART_BYTES],
            },
            Modded::Sound {
                file: 0,
                place: Some(5),
                within_m: 40.0,
            },
            Modded::Sound {
                file: 1,
                place: None,
                within_m: 1.0,
            },
            Modded::Put(Box::new(put(8, shown("A", THINGS)))),
            Modded::Down(3),
            Modded::PutFeet {
                number: 1,
                feet: vec![(199, 4.5)],
            },
            Modded::Said("Up.".to_owned()),
        ] {
            let bytes = message.encode();
            assert_eq!(Modded::decode(&bytes).unwrap(), message);
            for cut in 0..bytes.len() {
                assert!(Modded::decode(&bytes[..cut]).is_err());
            }
        }
    }

    #[test]
    fn what_is_asked_for_survives_the_trip() {
        let ask = ModAsk { file: 9, part: 300 };
        let bytes = ask.encode();
        assert_eq!(ModAsk::decode(&bytes), Ok(ask));
        for cut in 0..bytes.len() {
            assert!(ModAsk::decode(&bytes[..cut]).is_err());
        }
        let far = ModAsk {
            file: 0,
            part: u32::MAX,
        };
        assert!(ModAsk::decode(&far.encode()).is_err());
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
            Modded::World(vec![with_files([0, 5])]),
            Modded::World(vec![with_files([5, MOST_FILE_BYTES as u32 + 1])]),
            Modded::World(vec![with_files([4 << 20; 2]); 3]),
            Modded::Part {
                file: MOST_WORLD_FILES as u32,
                part: 0,
                bytes: vec![1],
            },
            Modded::Part {
                file: 0,
                part: 512,
                bytes: vec![1],
            },
            Modded::Part {
                file: 0,
                part: 0,
                bytes: vec![1; FILE_PART_BYTES + 1],
            },
            Modded::Sound {
                file: 0,
                place: None,
                within_m: f32::NAN,
            },
            Modded::Put(Box::new(put(9, shown("A", THINGS)))),
            Modded::Put(Box::new(put(1, with_files([1, 2])))),
            Modded::PutFeet {
                number: 1,
                feet: vec![(200, 0.0)],
            },
            Modded::Said("x".repeat(301)),
        ] {
            assert!(Modded::decode(&bad.encode()).is_err());
        }
    }
}
