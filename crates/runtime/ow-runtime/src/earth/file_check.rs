//! What is to be said of the files of a mod before it is used.

use super::skin_files::{Ready, make_character, make_ready};
use super::skins::shows;
use crate::play::LONGEST_MOD_SOUND_S;
use ow_math::Vec3;
use ow_mods::{FileKind, Mod, Model, Skin};
use ow_port_audio::AudioPort;
use ow_port_codec::CodecPort;
use ow_port_models::{CharacterNotes, ModelPort};
use std::collections::BTreeMap;

/// A model of this many corners or more takes its time to draw, wherever it
/// stands.
const HEAVY_VERTICES: usize = 50_000;

/// The longest that is shown of what a character's file says, in characters.
const LONGEST_SAID: usize = 80;

/// What the files of a mod hold.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FilesSeen {
    /// A line on each file.
    pub about: Vec<String>,
    /// A line for each thing that is wrong or may have been overlooked.
    pub problems: Vec<String>,
}

/// Opens the files of a mod with the adapters of a client, as those of players
/// will, and says what is in them. A server opens none. Without `audio`, sounds
/// are left alone.
pub fn look_into_files(
    it: &Mod,
    models: &dyn ModelPort,
    codec: &dyn CodecPort,
    mut audio: Option<&mut dyn AudioPort>,
) -> FilesSeen {
    let mut seen = FilesSeen::default();
    let mut ready: BTreeMap<&str, Ready> = BTreeMap::new();
    for note in &it.things.files {
        let name = note.name.as_str();
        let Some(bytes) = it.files.get(name) else {
            seen.problems.push(format!("{name} is not there"));
            continue;
        };
        let size = format!("{} KiB", bytes.len().div_ceil(1024));
        if note.kind == FileKind::Sound {
            let opened = audio.as_mut().map(|audio| {
                let sound = audio.load_sound_within(bytes, LONGEST_MOD_SOUND_S)?;
                audio.unload_sound(sound)
            });
            match opened {
                None => (seen.about).push(format!("{name}: a sound, {size}, not opened")),
                Some(Ok(())) => seen.about.push(format!("{name}: a sound, {size}")),
                Some(Err(error)) => seen.problems.push(format!("{name}: {error}")),
            }
            if note.words.is_empty() {
                seen.problems.push(format!(
                    "{name}: nothing says what is to be heard, for players who cannot hear it: \
                     file {name} WORDS"
                ));
            }
            continue;
        }
        if note.kind == FileKind::Character {
            match make_character(models, bytes, None) {
                Ok((made, notes)) => {
                    seen.about.push(format!(
                        "{name}: a character of {} corners in {} materials, {:.2} high beside \
                         somebody of 1.80, with pictures of {} KiB, {size}{}",
                        made.vertices(),
                        made.parts.len(),
                        made.height_m,
                        made.texture_bytes().div_ceil(1024),
                        said_of(&notes)
                    ));
                    seen.problems.extend(kept_back(name, &notes));
                }
                Err(why) => seen.problems.push(format!("{name}: {why}")),
            }
            continue;
        }
        match make_ready(models, codec, note.kind, bytes, None) {
            Ok(made) => {
                seen.about.push(about(name, &made, &size));
                if made.vertices() > HEAVY_VERTICES {
                    let many = made.vertices();
                    seen.problems.push(format!(
                        "{name}: {many} corners are many for one thing in a town"
                    ));
                }
                ready.insert(name, made);
            }
            Err(why) => seen.problems.push(format!("{name}: {why}")),
        }
    }
    for (name, model) in &it.things.models {
        seen.problems.extend(goes_through(name, model, &ready));
    }
    seen
}

/// What a character's file says of who made it and how it may be used.
fn said_of(notes: &CharacterNotes) -> String {
    let mut said = String::new();
    let authors = notes.authors.join(", ");
    for (word, text) in [
        ("called", &notes.title),
        ("by", &authors),
        ("under", &notes.licence),
    ] {
        // It comes from a stranger, and is shown where text has colours and bells.
        let text: String = (text.chars())
            .filter(|letter| !letter.is_control())
            .take(LONGEST_SAID)
            .collect();
        if !text.trim().is_empty() {
            said.push_str(&format!(", {word} {}", text.trim()));
        }
    }
    said
}

/// Whoever made a character may have kept something back that a mod does with it.
fn kept_back(name: &str, notes: &CharacterNotes) -> Vec<String> {
    let mut kept = Vec::new();
    if !notes.for_everybody {
        kept.push(format!(
            "{name}: its file does not say that everybody may appear as it, and in a mod \
             everybody can: ask whoever made it"
        ));
    }
    if !notes.may_be_passed_on {
        kept.push(format!(
            "{name}: its file does not say that it may be passed on, and a mod passes it on to \
             every player: ask whoever made it"
        ));
    }
    kept
}

fn about(name: &str, made: &Ready, size: &str) -> String {
    let pictures: Vec<String> = (made.textures.iter())
        .map(|picture| format!("{} by {}", picture.width, picture.height))
        .collect();
    let pictures = pictures.join(", ");
    if made.is_picture {
        return format!("{name}: a picture of {pictures} dots, {size}");
    }
    let across = made.highest - made.lowest;
    let mut line = format!(
        "{name}: a model of {} triangles in {} materials, {:.2} wide, {:.2} high and {:.2} deep, \
         {size}",
        made.triangles(),
        made.parts.len(),
        across.x,
        across.y,
        across.z
    );
    if !pictures.is_empty() {
        line.push_str(&format!(", with pictures of {pictures} dots"));
    }
    line
}

/// The corners of the box round a skin, by the axes of the model it is on.
fn bounds(skin: &Skin, made: &Ready) -> (Vec3, Vec3) {
    let (worn, _) = shows(skin);
    let mut lowest = Vec3::splat(f32::INFINITY);
    let mut highest = Vec3::splat(f32::NEG_INFINITY);
    for corner in 0..8 {
        let pick = |axis: u8, low: f32, high: f32| {
            if corner >> axis & 1 == 0 { low } else { high }
        };
        let (low, high) = (made.lowest, made.highest);
        let at = Vec3::new(
            pick(0, low.x, high.x),
            pick(1, low.y, high.y),
            pick(2, low.z, high.z),
        );
        let at = worn.at + worn.rotation.rotate(at.mul_elements(worn.scale));
        lowest = lowest.min(at);
        highest = highest.max(at);
    }
    (lowest, highest)
}

/// Says so where players would go through a model from a file, with a line
/// that puts an end to it.
fn goes_through(name: &str, model: &Model, ready: &BTreeMap<&str, Ready>) -> Option<String> {
    let made = |skin: &Skin| {
        let made = ready.get(skin.file.as_str())?;
        (!made.is_picture).then(|| bounds(skin, made))
    };
    let around = model.skins.iter().filter_map(made);
    let around = around.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)));
    let (lowest, highest) = around.filter(|_| model.pieces.is_empty())?;
    let (middle, size) = ((lowest + highest) * 0.5, highest - lowest);
    // No solid is thinner than this.
    let size = size.max(Vec3::splat(0.01));
    Some(format!(
        "{name}: players go through it, for nothing in it is solid; a box round it is: solid box \
         {:.2} {:.2} {:.2} {:.2} {:.2} {:.2}",
        middle.x, middle.y, middle.z, size.x, size.y, size.z
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ow_null::{NullAudio, NullCodec, NullModels};
    use std::sync::Arc;

    #[test]
    fn what_the_adapters_cannot_read_is_told_with_what_was_forgotten() {
        let text = "mod a\ntitle A\nversion 1\nfor 1\nfile b.png\nfile c.wav\n\
                    file d.wav a gong\nmodel m\npicture b.png 0 1 0 2 1\nend model\n";
        let mut it = Mod::parse(text).unwrap();
        let sound = ow_sound::Recipe::Tick.wav();
        let png = b"\x89PNG\r\n\x1a\n rubbish";
        assert!(NullCodec.decode_image(png, 64).is_err());
        it.bring(
            [
                ("b.png".to_owned(), Arc::from(&png[..])),
                ("c.wav".to_owned(), Arc::from(sound.as_slice())),
                ("d.wav".to_owned(), Arc::from(sound)),
            ]
            .into(),
        )
        .unwrap();
        let seen = look_into_files(&it, &NullModels, &NullCodec, None);
        assert!(seen.about[0].ends_with("not opened"), "{seen:?}");
        let mut audio = NullAudio::new();
        let seen = look_into_files(&it, &NullModels, &NullCodec, Some(&mut audio));
        assert_eq!(seen.about.len(), 2, "{seen:?}");
        let [picture, words] = seen.problems.as_slice() else {
            panic!("{seen:?}");
        };
        assert!(picture.starts_with("b.png: ") && words.ends_with("file c.wav WORDS"));
    }

    #[test]
    fn a_line_is_offered_that_makes_a_model_solid() {
        let text = "mod a\ntitle A\nversion 1\nfor 1\nfile b.glb\n\
                    model m\nmesh b.glb 1 0 0 2\nend model\n";
        let it = Mod::parse(text).unwrap();
        let made = Ready {
            lowest: Vec3::new(-1.0, 0.0, -0.5),
            highest: Vec3::new(1.0, 3.0, 0.5),
            ..Ready::default()
        };
        let ready = [("b.glb", made)].into();
        let line = goes_through("m", &it.things.models["m"], &ready).unwrap();
        let (_, solid) = line.split_once("solid box").unwrap();
        assert_eq!(solid, " 1.00 3.00 0.00 4.00 6.00 2.00");
        let whole = text.replace("end model", &format!("solid box{solid}\nend model"));
        let it = Mod::parse(&whole).unwrap();
        assert_eq!(goes_through("m", &it.things.models["m"], &ready), None);
    }
}
