//! The characters that mods bring, made ready for whoever looks like one.
//!
//! A character takes a good deal of memory, and a world may bring dozens, so one is made only
//! once somebody near looks like it. What comes of it is given to whoever draws people.

use super::skin_files::make_character;
use super::tiles::TileInbox;
use crate::body::Figure;
use crate::steps::{self, Step};
use crate::{ClientPorts, ModsHere};
use ow_port_task::TaskId;
use ow_port_telemetry::Severity;
use std::collections::BTreeSet;
use std::sync::Arc;

/// The most that the pictures of a world's characters may take where they are drawn, in bytes,
/// and the most corners they may have. Whoever looks like one that comes after that is drawn as
/// the rest of their guise says.
const MOST_TEXTURE_BYTES: usize = 64 * 1024 * 1024;
const MOST_VERTICES: usize = 400_000;
/// A character is made ready with the other files of mods.
const PRIORITY: f32 = -1.0;

/// A character by its number, once it is ready, or nothing if it cannot be shown.
pub(crate) type Made = (u8, Option<Figure>);

/// Makes characters ready.
#[derive(Default)]
pub(crate) struct CharacterLayer {
    /// The mods they are of, by when they came.
    read: Option<u64>,
    wanted: BTreeSet<u8>,
    /// Those that were begun. They go on being asked for until they are there.
    begun: BTreeSet<u8>,
    making: Option<(u8, TaskId)>,
    texture_bytes: usize,
    vertices: usize,
}

impl CharacterLayer {
    /// Makes those ready that are `wanted` now or were before, one at a time, and gives the one
    /// that is done.
    pub(crate) fn update(
        &mut self,
        ports: &mut ClientPorts,
        inbox: &mut TileInbox,
        here: &ModsHere,
        wanted: BTreeSet<u8>,
    ) -> Option<Made> {
        if self.read != Some(here.count) {
            *self = Self {
                read: Some(here.count),
                ..Self::default()
            };
        }
        self.wanted.extend(wanted.difference(&self.begun));
        let mut done = None;
        if let Some((number, task)) = self.making {
            let ((), output) = inbox.take_job(|id| (id == task).then_some(()))?;
            self.making = None;
            let made = steps::outcome::<Result<Figure, String>>(output)
                .unwrap_or_else(|| Err("it could not be read".to_owned()));
            let made = made.and_then(|figure| self.has_room(figure));
            if let Err(why) = &made {
                let name = (here.characters().nth(usize::from(number)))
                    .map_or_else(String::new, |it| it.shown);
                let text = format!("the character {name} is not shown: {why}");
                (ports.telemetry).log(Severity::Warning, "earth_viewer", &text);
            }
            done = Some((number, made.ok()));
        }
        let next = self.wanted.iter().find_map(|number| {
            let character = here.characters().nth(usize::from(*number))?;
            Some((*number, Arc::clone(here.files.get(character.file)?)))
        });
        if let Some((number, bytes)) = next {
            self.wanted.remove(&number);
            self.begun.insert(number);
            let models = Arc::clone(&ports.models);
            let blocks = ports.render.capabilities().block_pictures;
            let make = move || {
                let made = make_character(models.as_ref(), &bytes, blocks);
                Step::Done(made.map(|(figure, _)| figure))
            };
            let task = steps::spawn(ports.task.as_mut(), PRIORITY, Box::new(make));
            self.making = Some((number, task));
        }
        done
    }

    fn has_room(&mut self, figure: Figure) -> Result<Figure, String> {
        let (bytes, vertices) = (
            self.texture_bytes + figure.texture_bytes(),
            self.vertices + figure.vertices(),
        );
        if bytes > MOST_TEXTURE_BYTES || vertices > MOST_VERTICES {
            return Err("the characters of all mods together are too large".to_owned());
        }
        (self.texture_bytes, self.vertices) = (bytes, vertices);
        Ok(figure)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FilesHere;
    use ow_mods::{FileDigest, Things, Version};
    use ow_session::{FileShown, ModShown};

    #[test]
    fn one_that_goes_on_being_asked_for_is_made_once() {
        const TEXT: &str = "file cat.vrm\ncharacter cat cat.vrm\n";
        let bytes = b"glTF";
        let mut here = ModsHere {
            count: 1,
            mods: vec![ModShown {
                id: "zoo".to_owned(),
                title: "Zoo".to_owned(),
                version: Version(1, 0, 0),
                things_text: TEXT.to_owned(),
                things: Things::parse(TEXT).unwrap(),
                files: vec![FileShown {
                    bytes: bytes.len() as u32,
                    digest: FileDigest::of(bytes),
                }],
            }],
            files: FilesHere::default(),
            ..ModsHere::default()
        };
        here.files.turn_to(&here.mods);
        assert_eq!(here.files.asks(0.0).len(), 1);
        here.files.take(0, 0, bytes).unwrap();
        let (mut ports, mut inbox) = (ClientPorts::null(), TileInbox::new());
        let mut layer = CharacterLayer::default();
        let mut made = |layer: &mut CharacterLayer, here: &ModsHere| {
            let frames = (0..12).filter_map(|_| {
                inbox.collect(&mut ports, 0.02);
                layer.update(&mut ports, &mut inbox, here, [0, 7].into())
            });
            frames.map(|(number, _)| number).collect::<Vec<u8>>()
        };
        assert_eq!(made(&mut layer, &here), [0]);
        // And once more in the next world.
        here.count = 2;
        assert_eq!(made(&mut layer, &here), [0]);
    }
}
