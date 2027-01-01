//! A mod and its files in one file, to pass on.
//!
//! It is a ZIP archive whose files are stored as they are: models, pictures and sounds are
//! packed already. Any program that opens archives opens one, and the same mod always comes to
//! the same bytes. An archive that another program made is read too, if it packed nothing.

use crate::files::{FileKind, Files};
use crate::parse::{MOST_BYTES, Mod, ModError};
use crate::{MOST_FILE_BYTES, MOST_MOD_FILE_BYTES};
use std::fmt;

/// The largest bundle that is read, in bytes: a full mod, and room for what stands about it.
pub const MOST_BUNDLE_BYTES: usize = MOST_MOD_FILE_BYTES + MOST_BYTES + 256 * 1024;

/// How every archive with something in it begins.
const LOCAL_MAGIC: u32 = 0x0403_4b50;
/// How a line of its list of contents begins, and the end of that list.
const ENTRY_MAGIC: u32 = 0x0201_4b50;
const END_MAGIC: u32 = 0x0605_4b50;
/// How long each of the three is without the names in it, in bytes.
const LOCAL_BYTES: usize = 30;
const ENTRY_BYTES: usize = 46;
const END_BYTES: usize = 22;
/// The longest note there may be after the end of the list, in bytes.
const MOST_NOTE_BYTES: usize = 65_535;
/// The version of the format a program needs to read what is written here: 2.0.
const NEEDS_VERSION: u16 = 20;
/// Names are in UTF-8.
const UTF_8: u16 = 1 << 11;
/// What is in it is locked with a word.
const LOCKED: u16 = 1;
/// The day written for each file, 1 January 1980, as the format counts days: a bundle says
/// nothing of when it was made.
const NO_DAY: u16 = 0x21;
/// The most entries that are looked at.
const MOST_ENTRIES: usize = 256;

/// Why a bundle was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BundleError {
    /// It is no archive, or one that is cut off or spoiled.
    NotWhole,
    /// It is larger than any mod.
    TooLarge,
    /// A file in it is packed or locked in a way that is not read here.
    Packed(String),
    /// There is no mod in it, or there are several.
    NotOneMod(usize),
    /// The mod in it was refused.
    Mod(ModError),
}

impl fmt::Display for BundleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotWhole => f.write_str("it is not a whole ZIP archive"),
            Self::TooLarge => write!(f, "a bundle is at most {MOST_BUNDLE_BYTES} bytes"),
            Self::Packed(name) => write!(
                f,
                "{name} is packed in the archive: make the bundle without compression, or with \
                 the game's own tool"
            ),
            Self::NotOneMod(count) => {
                write!(
                    f,
                    "a bundle has one file that ends in .mod, and this {count}"
                )
            }
            Self::Mod(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for BundleError {}

/// A mod in one file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bundle;

impl Bundle {
    /// Whether a file begins as a bundle does.
    pub fn is_one(bytes: &[u8]) -> bool {
        bytes.starts_with(&LOCAL_MAGIC.to_le_bytes())
    }

    /// A mod as one file: its text as it was written, and the files it names.
    pub fn write(it: &Mod) -> Vec<u8> {
        let name = format!("{}.mod", it.id);
        // Files that another mod lent it are not its own to pass on.
        let own = Mod::parse(&it.text).unwrap_or_default();
        let files = (own.things.files.iter())
            .filter_map(|note| Some((note.name.as_str(), &**it.files.get(&note.name)?)));
        let mut archive = Archive::default();
        archive.add(&name, it.text.as_bytes());
        for (name, bytes) in files {
            archive.add(name, bytes);
        }
        archive.end()
    }

    /// Reads the mod out of one. What is in the archive besides the mod and the files it names,
    /// such as a note on who made it, is passed over.
    pub fn read(bytes: &[u8]) -> Result<Mod, BundleError> {
        if bytes.len() > MOST_BUNDLE_BYTES {
            return Err(BundleError::TooLarge);
        }
        let inside = contents(bytes).ok_or(BundleError::NotWhole)?;
        let mods: Vec<&Inside<'_>> = inside
            .iter()
            .filter(|file| file.name.ends_with(".mod"))
            .collect();
        let [file] = mods[..] else {
            return Err(BundleError::NotOneMod(mods.len()));
        };
        let text = std::str::from_utf8(file.bytes()?)
            .map_err(|_| BundleError::Mod(ModError::whole(format!("{} is not text", file.name))))?;
        let mut it = Mod::parse(text).map_err(BundleError::Mod)?;
        let mut files = Files::new();
        for note in &it.things.files {
            if let Some(file) = inside.iter().find(|file| file.name == note.name) {
                files.insert(note.name.clone(), file.bytes()?.into());
            }
        }
        it.bring(files).map_err(BundleError::Mod)?;
        Ok(it)
    }
}

/// A file in an archive.
struct Inside<'a> {
    /// Its name without the folders it is in.
    name: &'a str,
    bytes: &'a [u8],
    crc: u32,
    /// Whether it is stored as it is.
    is_plain: bool,
}

impl<'a> Inside<'a> {
    fn bytes(&self) -> Result<&'a [u8], BundleError> {
        if !self.is_plain {
            return Err(BundleError::Packed(self.name.to_owned()));
        }
        if crc_32(self.bytes) != self.crc {
            return Err(BundleError::NotWhole);
        }
        Ok(self.bytes)
    }
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    let bytes = bytes.get(at..at.checked_add(2)?)?;
    Some(u16::from_le_bytes(bytes.try_into().ok()?))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let bytes = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

/// The files in an archive that a mod may be made of, or `None` if it does not read.
fn contents(bytes: &[u8]) -> Option<Vec<Inside<'_>>> {
    let last = bytes.len().checked_sub(END_BYTES)?;
    let first = last.saturating_sub(MOST_NOTE_BYTES);
    let end = (first..=last)
        .rev()
        .find(|at| u32_at(bytes, *at) == Some(END_MAGIC))?;
    let count = usize::from(u16_at(bytes, end + 10)?);
    let mut at = u32_at(bytes, end + 16)? as usize;
    if count > MOST_ENTRIES {
        return None;
    }
    let mut inside = Vec::new();
    for _ in 0..count {
        if u32_at(bytes, at)? != ENTRY_MAGIC {
            return None;
        }
        let (flags, method) = (u16_at(bytes, at + 8)?, u16_at(bytes, at + 10)?);
        let crc = u32_at(bytes, at + 16)?;
        let packed = u32_at(bytes, at + 20)? as usize;
        let whole = u32_at(bytes, at + 24)? as usize;
        let name_bytes = usize::from(u16_at(bytes, at + 28)?);
        let more = usize::from(u16_at(bytes, at + 30)?) + usize::from(u16_at(bytes, at + 32)?);
        let local = u32_at(bytes, at + 42)? as usize;
        let name_at = at + ENTRY_BYTES;
        let name = bytes.get(name_at..name_at + name_bytes)?;
        at = name_at + name_bytes + more;
        // A name in no known letters is none that a mod gives a file.
        let Ok(path) = std::str::from_utf8(name) else {
            continue;
        };
        let name = path.rsplit('/').next().unwrap_or(path);
        let is_of_a_mod = name.ends_with(".mod") || FileKind::of(name).is_some();
        // Some programs put notes of their own beside each file under nearly its name.
        if !is_of_a_mod || name.starts_with('.') || path.starts_with("__MACOSX/") {
            continue;
        }
        if u32_at(bytes, local)? != LOCAL_MAGIC {
            return None;
        }
        let names =
            usize::from(u16_at(bytes, local + 26)?) + usize::from(u16_at(bytes, local + 28)?);
        let from = local + LOCAL_BYTES + names;
        let is_plain = method == 0 && flags & LOCKED == 0 && packed == whole;
        if is_plain && whole > MOST_FILE_BYTES {
            return None;
        }
        inside.push(Inside {
            name,
            bytes: bytes.get(from..from.checked_add(packed)?)?,
            crc,
            is_plain,
        });
    }
    Some(inside)
}

/// An archive as it is written.
#[derive(Default)]
struct Archive {
    bytes: Vec<u8>,
    list: Vec<u8>,
    count: u16,
}

impl Archive {
    fn add(&mut self, name: &str, contents: &[u8]) {
        let begins = self.bytes.len() as u32;
        let size = contents.len() as u32;
        let mut about = Vec::new();
        for number in [NEEDS_VERSION, UTF_8, 0, 0, NO_DAY] {
            about.extend(number.to_le_bytes());
        }
        for number in [crc_32(contents), size, size] {
            about.extend(number.to_le_bytes());
        }
        about.extend((name.len() as u16).to_le_bytes());
        about.extend(0_u16.to_le_bytes());

        self.bytes.extend(LOCAL_MAGIC.to_le_bytes());
        self.bytes.extend(&about);
        self.bytes.extend(name.as_bytes());
        self.bytes.extend(contents);

        self.list.extend(ENTRY_MAGIC.to_le_bytes());
        self.list.extend(NEEDS_VERSION.to_le_bytes());
        self.list.extend(&about);
        // No note, the first disk, and nothing about the file as a file.
        self.list.extend([0; 10]);
        self.list.extend(begins.to_le_bytes());
        self.list.extend(name.as_bytes());
        self.count += 1;
    }

    fn end(mut self) -> Vec<u8> {
        let (begins, size) = (self.bytes.len() as u32, self.list.len() as u32);
        self.bytes.extend(&self.list);
        self.bytes.extend(END_MAGIC.to_le_bytes());
        self.bytes.extend([0; 4]);
        self.bytes.extend(self.count.to_le_bytes());
        self.bytes.extend(self.count.to_le_bytes());
        self.bytes.extend(size.to_le_bytes());
        self.bytes.extend(begins.to_le_bytes());
        self.bytes.extend(0_u16.to_le_bytes());
        self.bytes
    }
}

/// The checksum that archives have of each file.
fn crc_32(bytes: &[u8]) -> u32 {
    /// What each half byte does to it.
    const TABLE: [u32; 16] = {
        let mut table = [0; 16];
        let mut index = 0;
        while index < 16 {
            let mut value = index as u32;
            let mut bit = 0;
            while bit < 4 {
                value = if value & 1 == 1 {
                    (value >> 1) ^ 0xedb8_8320
                } else {
                    value >> 1
                };
                bit += 1;
            }
            table[index] = value;
            index += 1;
        }
        table
    };
    let step = |sum: u32, half: u32| (sum >> 4) ^ TABLE[((sum ^ half) & 15) as usize];
    !bytes.iter().fold(u32::MAX, |sum, byte| {
        let byte = u32::from(*byte);
        step(step(sum, byte), byte >> 4)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bell() -> Mod {
        let text = "mod bell\ntitle Bell\nversion 1\nfor 1\nfile bell.wav\nfile sign.png\n";
        let mut it = Mod::parse(text).unwrap();
        let files: [(String, std::sync::Arc<[u8]>); 2] = [
            ("bell.wav".to_owned(), (*b"RIFF1234WAVEdata").into()),
            ("sign.png".to_owned(), (*b"\x89PNG\r\n\x1a\n").into()),
        ];
        it.bring(files.into()).unwrap();
        it
    }

    #[test]
    fn a_mod_comes_out_as_it_went_in() {
        let bytes = Bundle::write(&bell());
        assert!(Bundle::is_one(&bytes));
        assert_eq!(Bundle::read(&bytes).unwrap(), bell());
        assert_eq!(Bundle::write(&bell()), bytes);
        assert!(!Bundle::is_one(b"mod bell"));
    }

    #[test]
    fn the_checksum_is_the_one_archives_have() {
        assert_eq!(crc_32(b"123456789"), 0xcbf4_3926);
        assert_eq!(crc_32(b""), 0);
    }

    #[test]
    fn what_else_is_in_an_archive_is_passed_over() {
        let it = bell();
        let mut archive = Archive::default();
        archive.add("bell/readme.txt", b"By me.");
        archive.add("bell/other.ogg", b"OggS");
        archive.add("__MACOSX/bell/._bell.mod", b"?");
        archive.add("bell/bell.mod", it.text.as_bytes());
        for (name, bytes) in &it.files {
            archive.add(&format!("bell/{name}"), bytes);
        }
        let mut bytes = archive.end();
        assert_eq!(Bundle::read(&bytes).unwrap(), it);
        // With a note at its end.
        let note_at = bytes.len() - 2;
        bytes[note_at] = 3;
        bytes.extend(b"hey");
        assert_eq!(Bundle::read(&bytes).unwrap(), it);
    }

    #[test]
    fn what_is_no_bundle_is_refused_with_a_reason() {
        let none = Archive::default().end();
        assert_eq!(Bundle::read(&none), Err(BundleError::NotOneMod(0)));
        let whole = Bundle::write(&bell());
        // As if its first file were packed.
        let mut packed = whole.clone();
        let list = whole
            .windows(4)
            .position(|it| it == ENTRY_MAGIC.to_le_bytes());
        packed[list.unwrap() + 10] = 8;
        let error = Bundle::read(&packed).unwrap_err();
        assert_eq!(error, BundleError::Packed("bell.mod".to_owned()));
        let mut short = Archive::default();
        short.add("bell.mod", bell().text.as_bytes());
        let error = Bundle::read(&short.end()).unwrap_err();
        assert!(
            error.to_string().contains("bell.wav is not here"),
            "{error}"
        );
        assert_eq!(
            Bundle::read(&vec![0; MOST_BUNDLE_BYTES + 1]),
            Err(BundleError::TooLarge)
        );
    }

    #[test]
    fn a_spoiled_bundle_never_stops_the_reader() {
        let whole = Bundle::write(&bell());
        for at in 0..whole.len() {
            assert!(Bundle::read(&whole[..at]).is_err());
            for value in [0, 0xff, whole[at] ^ 1] {
                let mut other = whole.clone();
                other[at] = value;
                // It may still be one, and then it is whole.
                if let Ok(it) = Bundle::read(&other) {
                    assert_eq!(it, bell());
                }
            }
        }
    }
}
