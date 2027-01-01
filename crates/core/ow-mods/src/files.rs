//! The files a mod brings beside its text: models, pictures and sounds.
//!
//! Nothing here looks further into one than its first bytes. What is in it is
//! for the adapters that decode it, each within limits of its own. A server
//! never has to: it hands files on, and acts only by the mod's text.

use crate::things::Things;
use crate::words::shown;
use std::collections::BTreeMap;
use std::sync::Arc;

/// The most files one mod brings.
pub const MOST_FILES: usize = 32;
/// The largest file, in bytes.
pub const MOST_FILE_BYTES: usize = 4 * 1024 * 1024;
/// The most that the files of one mod take together, in bytes.
pub const MOST_MOD_FILE_BYTES: usize = 8 * 1024 * 1024;
/// The most that the files of all mods of a world take together, in bytes.
pub const MOST_WORLD_FILE_BYTES: usize = 16 * 1024 * 1024;

/// The longest name of a file, in characters.
const LONGEST_NAME: usize = 48;
/// The longest that is said of a file, in characters.
const LONGEST_WORDS: usize = 60;

/// The contents of a mod's files, by name.
pub type Files = BTreeMap<String, Arc<[u8]>>;

/// What a file is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FileKind {
    /// A model: binary glTF 2.0.
    Model,
    /// A picture: PNG, JPEG or KTX2.
    Picture,
    /// A character that a player can be: a VRM.
    Character,
    /// A sound: WAV or Ogg Vorbis.
    Sound,
}

impl FileKind {
    /// What the end of a file's name says it is.
    pub fn of(name: &str) -> Option<Self> {
        Some(match name.rsplit_once('.')?.1 {
            "glb" => Self::Model,
            "png" | "jpg" | "ktx2" => Self::Picture,
            "vrm" => Self::Character,
            "wav" | "ogg" => Self::Sound,
            _ => return None,
        })
    }
}

/// A file that a mod says it brings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileNote {
    /// Its name, which is no path.
    pub name: String,
    /// What it is, from its name.
    pub kind: FileKind,
    /// What is to be heard in a sound, for players who cannot hear it.
    /// Empty where the mod does not say.
    pub words: String,
}

/// Reads `NAME [WORDS]`.
pub(crate) fn note(text: &str) -> Result<FileNote, String> {
    let (name, words) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    let plain = |byte: u8| {
        byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
    };
    let stem = name.rsplit_once('.').map_or("", |(stem, _)| stem);
    if stem.is_empty() || name.len() > LONGEST_NAME || !stem.bytes().all(plain) {
        return Err(format!(
            "a file's name is up to {LONGEST_NAME} lower-case letters, digits, hyphens and \
             underscores before its ending, not {name:?}"
        ));
    }
    let kind = FileKind::of(name).ok_or_else(|| {
        format!("a file is a .glb, .vrm, .png, .jpg, .ktx2, .wav or .ogg, which {name:?} is not")
    })?;
    let words = words.trim();
    if !words.is_empty() && kind != FileKind::Sound {
        return Err("only of a sound is said what is to be heard".to_owned());
    }
    Ok(FileNote {
        name: name.to_owned(),
        kind,
        words: if words.is_empty() {
            String::new()
        } else {
            shown(words, "what is to be heard", LONGEST_WORDS)?
        },
    })
}

/// Whether a file begins as its name says it is.
fn begins_right(name: &str, bytes: &[u8]) -> bool {
    match name.rsplit_once('.').map(|(_, ending)| ending) {
        Some("glb" | "vrm") => bytes.starts_with(b"glTF"),
        Some("ktx2") => bytes.starts_with(b"\xabKTX 20\xbb\r\n\x1a\n"),
        Some("png") => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        Some("jpg") => bytes.starts_with(&[0xff, 0xd8, 0xff]),
        Some("wav") => bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WAVE"),
        Some("ogg") => bytes.starts_with(b"OggS"),
        _ => false,
    }
}

/// What is wrong with the files of a mod, if anything is: there has to be
/// each that `things` names and no other, none too large and each what its
/// name says.
pub(crate) fn check(things: &Things, files: &Files) -> Result<(), String> {
    let mut all_bytes = 0;
    for note in &things.files {
        let name = &note.name;
        let bytes = files
            .get(name)
            .ok_or_else(|| format!("its file {name} is not here"))?;
        if bytes.len() > MOST_FILE_BYTES {
            return Err(format!(
                "its file {name} is {} bytes, and one is at most {MOST_FILE_BYTES}",
                bytes.len()
            ));
        }
        if !begins_right(name, bytes) {
            return Err(format!("its file {name} is not what its name says"));
        }
        all_bytes += bytes.len();
    }
    if files.len() > things.files.len() {
        return Err("there are files with it that it does not name".to_owned());
    }
    if all_bytes > MOST_MOD_FILE_BYTES {
        return Err(format!(
            "its files take {all_bytes} bytes, and those of one mod at most {MOST_MOD_FILE_BYTES}"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_leads_nowhere_else() {
        assert_eq!(note("boat.glb").unwrap().kind, FileKind::Model);
        assert_eq!(note("cat.vrm").unwrap().kind, FileKind::Character);
        assert_eq!(note("sign.ktx2").unwrap().kind, FileKind::Picture);
        let bell = note("bell_2.ogg  a bell rings ").unwrap();
        assert_eq!(
            (bell.kind, bell.words.as_str()),
            (FileKind::Sound, "a bell rings")
        );
        for bad in [
            "",
            ".glb",
            "../a.glb",
            "a/b.glb",
            "a\\b.png",
            "c:a.png",
            "a.b.png",
            "A.png",
            "a.exe",
            "a",
            "a.png a picture",
            "a.ogg \u{202e}x",
        ] {
            assert!(note(bad).is_err(), "{bad:?}");
        }
        assert!(note(&format!("{}.png", "a".repeat(60))).is_err());
    }

    #[test]
    fn files_have_to_be_those_that_are_named() {
        let things = Things::parse("file a.png\nfile b.wav\n").unwrap();
        let png: Arc<[u8]> = Arc::from(&b"\x89PNG\r\n\x1a\n..."[..]);
        let wav: Arc<[u8]> = Arc::from(&b"RIFF....WAVE"[..]);
        let mut files = Files::from([("a.png".to_owned(), Arc::clone(&png))]);
        assert!(check(&things, &files).unwrap_err().contains("b.wav"));
        files.insert("b.wav".to_owned(), Arc::clone(&png));
        assert!(check(&things, &files).unwrap_err().contains("name says"));
        files.insert("b.wav".to_owned(), wav);
        assert_eq!(check(&things, &files), Ok(()));
        files.insert("c.png".to_owned(), png);
        assert!(check(&things, &files).is_err());
        files.remove("c.png");
        let mut large = b"RIFF....WAVE".to_vec();
        large.resize(MOST_FILE_BYTES + 1, 0);
        files.insert("b.wav".to_owned(), large.into());
        assert!(check(&things, &files).unwrap_err().contains("at most"));
    }
}
