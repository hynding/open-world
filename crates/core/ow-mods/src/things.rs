//! Models, made of simple solids or read from files, where they stand, and what
//! is heard there.

use crate::ModError;
use crate::files::{FileKind, FileNote, MOST_FILES, note};
use crate::kit::kit_model;
use crate::map::MapReader;
use crate::words::{ends, id, number, shown};
use ow_assembly::{Piece, PieceShape};
use ow_built::Changes;
use ow_destruction::Material;
use ow_math::{Quat, Vec3};
use ow_props::Prop;
use std::collections::{BTreeMap, BTreeSet};

/// The most text that models and places may take in one mod, in bytes.
pub const MOST_THINGS_BYTES: usize = 64 * 1024;
/// The most models in one mod.
pub const MOST_MODELS: usize = 32;
/// The most pieces in one model.
pub const MOST_PIECES: usize = 512;
/// The most places in one mod.
pub const MOST_PLACES: usize = 200;
/// The most pieces that stand in the world for all mods together, counting a
/// model again wherever it stands. One of the game's detailed models counts for as many plain
/// pieces as it takes to draw ([`Piece::weight`]).
pub const MOST_STANDING: usize = 8_192;

/// The most files and pictures that one model is dressed in.
pub const MOST_SKINS: usize = 16;
/// The most people that one mod puts in the world.
pub const MOST_PEOPLE: usize = 24;
/// The most lines that one of them has to say.
pub const MOST_LINES: usize = 4;
/// The longest line one of them says, in characters.
pub const LONGEST_LINE: usize = 100;
/// The most characters that one mod has for players to be.
pub const MOST_CHARACTERS: usize = 8;
/// The most sounds that the places of one mod make by themselves.
pub const MOST_PLACE_SOUNDS: usize = 16;

/// The most colours that the lit pieces of a model shine in. Each is drawn
/// by itself.
const MOST_LIGHTS: usize = 8;

/// How far from its foot a model may reach along each axis, in metres.
const REACH_M: (f64, f64) = (-100.0, 100.0);
/// How large a piece may be along each axis, in metres.
const SIZE_M: (f64, f64) = (0.01, 100.0);
/// How high over the ground something may be put, in metres; a little under
/// it for a footing.
pub const RAISED_M: (f64, f64) = (-5.0, 400.0);
/// How many times its size a model may be put up in.
pub const SIZED: (f64, f64) = (0.25, 4.0);
/// How near the use control may be offered, in metres.
const OFFERED_WITHIN_M: (f64, f64) = (1.0, 12.0);
/// The longest thing the use control may be said to do, in characters.
const LONGEST_OFFER: usize = 60;
/// How much larger a model from a file may be put up than it was made, and how
/// much smaller.
const SCALE: (f64, f64) = (0.001, 1_000.0);
/// How far off a sound may be heard, in metres.
pub const HEARD_M: (f64, f64) = (1.0, 300.0);
/// How often one may come again, in seconds.
const EVERY_S: (f64, f64) = (1.0, 86_400.0);
/// The colour a solid that is not seen is drawn in for as long as what it
/// belongs to has not come.
const UNSEEN_COLOR: [f32; 4] = [0.5, 0.5, 0.5, 1.0];
/// How many sides a prism may have.
const SIDES: (f64, f64) = (3.0, 24.0);

/// What something is made of.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Model {
    /// Its solids. X is to the right of someone who looks out from its
    /// front, Y is up from the ground, and its front looks along -Z.
    pub pieces: Vec<Piece>,
    /// What it is made of, which says how hard it is to break. Of `None` it
    /// cannot be broken.
    pub made_of: Option<Material>,
    /// The numbers of the pieces that are solid and not seen: what a model
    /// from a file is to bump into.
    pub unseen: BTreeSet<u32>,
    /// What it shows from files.
    pub skins: Vec<Skin>,
}

/// Something from a file that a model shows. What it is dressed in has no
/// part in what is solid or how it breaks: a server never looks into a file.
#[derive(Debug, Clone, PartialEq)]
pub struct Skin {
    /// The name of the file.
    pub file: String,
    /// Where the middle of a picture or the origin of a model is, by the axes
    /// of the model it is on, in metres.
    pub at: Vec3,
    /// How it is turned there.
    pub rotation: Quat,
    /// What is shown.
    pub shows: Shows,
}

/// What a [`Skin`] shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shows {
    /// The model in the file, so many times the size it was made.
    Mesh {
        /// How many times.
        scale: f32,
    },
    /// The picture in the file, flat, to be seen from the front.
    Picture {
        /// How wide and how high it is, in metres.
        size_m: [f32; 2],
        /// Whether it shines at night.
        lit: bool,
    },
}

/// What the use control does at a place.
#[derive(Debug, Clone, PartialEq)]
pub struct Offer {
    /// How near a player has to be, in metres.
    pub within_m: f64,
    /// What it does, in words that follow "Press E to".
    pub words: String,
}

/// A model put down in the world.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    /// What the script calls it.
    pub name: String,
    /// The name of the model that stands there, among those of [`Things`]. One that is
    /// put up in another size or colour has a model of its own there.
    pub model: String,
    /// What the line calls the model.
    pub word: String,
    /// How many times its size it is put up in.
    pub sized: f64,
    /// The colour, as linear red, green and blue, that it has in place of its main one.
    pub color: Option<[f32; 3]>,
    /// Where: degrees north and degrees east.
    pub at_deg: (f64, f64),
    /// The compass direction its front looks, in degrees.
    pub facing_deg: f64,
    /// How far over the ground its foot is, in metres.
    pub raised_m: f64,
    /// What the use control does there, if anything.
    pub offer: Option<Offer>,
}

/// What somebody whom a mod puts in the world does there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Does {
    /// They stand.
    #[default]
    Stands,
    /// They sit.
    Sits,
    /// They dance.
    Dances,
    /// They play the guitar.
    Plays,
}

impl Does {
    /// All of it, in the order it is offered.
    pub const ALL: [Self; 4] = [Self::Stands, Self::Sits, Self::Dances, Self::Plays];

    /// The word for it in a mod.
    pub fn word(self) -> &'static str {
        match self {
            Self::Stands => "stands",
            Self::Sits => "sits",
            Self::Dances => "dances",
            Self::Plays => "plays",
        }
    }

    fn from_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|does| does.word() == word)
    }
}

/// Somebody whom a mod puts in the world.
#[derive(Debug, Clone, PartialEq)]
pub struct Person {
    /// What they are called.
    pub name: String,
    /// Where: degrees north and degrees east.
    pub at_deg: (f64, f64),
    /// The compass direction they look, in degrees.
    pub facing_deg: f64,
    /// How far over the ground their feet are, in metres.
    pub raised_m: f64,
    /// What they do.
    pub does: Does,
    /// The number their looks follow from.
    pub looks: u32,
    /// What they say to whoever talks to them, one line after another.
    pub says: Vec<String>,
}

impl Person {
    /// Their name as players read it.
    pub fn shown_name(&self) -> String {
        read_as(&self.name)
    }
}

/// A character that a player can choose to be. They look like it and are in all else like
/// anybody: as tall, as fast and as easily hurt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Character {
    /// What it is called.
    pub name: String,
    /// The name of the file it is in.
    pub file: String,
}

impl Character {
    /// Its name as players read it.
    pub fn shown_name(&self) -> String {
        read_as(&self.name)
    }
}

/// A name as players read it: with a capital, and spaces for hyphens.
fn read_as(name: &str) -> String {
    let mut letters = name.chars();
    let first = letters.next().map(|letter| letter.to_ascii_uppercase());
    first
        .into_iter()
        .chain(letters)
        .map(|letter| if letter == '-' { ' ' } else { letter })
        .collect()
}

/// A sound that a place makes by itself.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaceSound {
    /// The place, by its number among those of the mod.
    pub place: usize,
    /// The name of the file.
    pub file: String,
    /// How far off it is heard, in metres.
    pub within_m: f64,
    /// How long it is from one beginning to the next, in seconds. Without
    /// it the sound goes on and on.
    pub every_s: Option<f64>,
}

/// The models of a mod and the places they stand at: all of it that has to
/// be known to draw and hear it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Things {
    /// The models, by name.
    pub models: BTreeMap<String, Model>,
    /// Where they stand, in the order they were written.
    pub places: Vec<Place>,
    /// The people it puts in the world.
    pub people: Vec<Person>,
    /// The characters it has for players to be.
    pub characters: Vec<Character>,
    /// The files it brings, in the order they were written.
    pub files: Vec<FileNote>,
    /// What is heard at its places.
    pub sounds: Vec<PlaceSound>,
    /// What it changes of the map.
    pub map: Changes,
}

impl Things {
    /// How many pieces stand in the world, counting a model again wherever it
    /// stands, and a detailed one for as many as it weighs.
    pub fn standing(&self) -> usize {
        let models = self
            .places
            .iter()
            .filter_map(|it| self.models.get(&it.model));
        models.map(Model::weight).sum()
    }

    /// Reads models and places from text: the `file`, `model`, `place`, `use`, `sound`,
    /// `person`, `says` and `character` lines of a mod, and those that change the map.
    pub fn parse(text: &str) -> Result<Self, ModError> {
        if text.len() > MOST_THINGS_BYTES {
            return Err(ModError::whole(format!(
                "models and places take more than {MOST_THINGS_BYTES} bytes"
            )));
        }
        let mut reader = ThingsReader::default();
        for (index, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let at = |reason| ModError {
                line: index + 1,
                reason,
            };
            if !reader.takes(line).map_err(at)? {
                return Err(at(format!("not a line of a model or a place: {line:?}")));
            }
        }
        reader.finish()
    }
}

/// Reads [`Things`] a line at a time.
#[derive(Debug, Default)]
pub(crate) struct ThingsReader {
    things: Things,
    open: Option<(String, Model)>,
    map: MapReader,
    /// Whether it reads the kit, which has more models than a mod may.
    is_kit: bool,
    /// The models that come from another mod, which is not at hand yet.
    borrowed: BTreeSet<String>,
}

impl ThingsReader {
    /// One that reads the kit.
    pub(crate) fn of_the_kit() -> Self {
        Self {
            is_kit: true,
            ..Self::default()
        }
    }

    /// Takes note that a model of this name comes from another mod.
    pub(crate) fn borrows(&mut self, name: &str) {
        self.borrowed.insert(name.to_owned());
    }

    /// The models it has read.
    pub(crate) fn into_models(self) -> BTreeMap<String, Model> {
        self.things.models
    }

    /// Takes a line. Gives false for one that is not about models or places.
    pub(crate) fn takes(&mut self, line: &str) -> Result<bool, String> {
        let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let rest = rest.trim();
        if self.open.is_some() && matches!(word, "mesh" | "picture") {
            let skin = if word == "mesh" {
                mesh(rest)?
            } else {
                picture(rest)?
            };
            let kind = if word == "mesh" {
                FileKind::Model
            } else {
                FileKind::Picture
            };
            self.named(&skin.file, kind)?;
            if let Some((_, model)) = &mut self.open {
                if model.skins.len() >= MOST_SKINS {
                    return Err(format!(
                        "a model has at most {MOST_SKINS} mesh and picture lines"
                    ));
                }
                model.skins.push(skin);
            }
            return Ok(true);
        }
        if let Some((name, model)) = &mut self.open {
            match word {
                "piece" | "solid" | "prop" => {
                    if model.pieces.len() >= MOST_PIECES {
                        return Err(format!("a model has at most {MOST_PIECES} pieces"));
                    }
                    if word == "solid" {
                        model.unseen.insert(model.pieces.len() as u32);
                        model.pieces.push(solid(rest)?);
                    } else if word == "prop" {
                        model.pieces.push(prop(rest)?);
                    } else {
                        model.pieces.push(piece(rest)?);
                    }
                }
                "made-of" => model.made_of = Some(material(rest)?),
                "end" => {
                    if rest != "model" {
                        return Err(format!("the model {name:?} ends with \"end model\""));
                    }
                    if model.pieces.len() == model.unseen.len() && model.skins.is_empty() {
                        return Err(format!("the model {name:?} has no pieces to be seen"));
                    }
                    let mut lights: Vec<[f32; 3]> = Vec::new();
                    for light in model.pieces.iter().filter_map(|piece| piece.light) {
                        if !lights.contains(&light) {
                            lights.push(light);
                        }
                    }
                    if lights.len() > MOST_LIGHTS {
                        return Err(format!(
                            "the lit pieces of a model have at most {MOST_LIGHTS} colours"
                        ));
                    }
                    if let Some((name, model)) = self.open.take() {
                        self.things.models.insert(name, model);
                    }
                }
                other => {
                    return Err(format!(
                        "a model has piece, prop, solid, mesh, picture and made-of lines and ends \
                         with \"end model\", not {other:?}"
                    ));
                }
            }
            return Ok(true);
        }
        if self.map.takes(word, rest)? {
            return Ok(true);
        }
        match word {
            "file" => {
                if self.things.files.len() >= MOST_FILES {
                    return Err(format!("a mod brings at most {MOST_FILES} files"));
                }
                let note = note(rest)?;
                if self.things.files.iter().any(|it| it.name == note.name) {
                    return Err(format!("{} is there twice", note.name));
                }
                self.things.files.push(note);
            }
            "sound" => {
                if self.things.sounds.len() >= MOST_PLACE_SOUNDS {
                    return Err(format!("a mod has at most {MOST_PLACE_SOUNDS} sound lines"));
                }
                let sound = self.place_sound(rest)?;
                self.things.sounds.push(sound);
            }
            "model" => {
                let name = id(Some(rest), "a model's name")?;
                if self.things.models.contains_key(&name) {
                    return Err(format!("there are two models called {name:?}"));
                }
                if self.things.models.len() >= MOST_MODELS && !self.is_kit {
                    return Err(format!("a mod has at most {MOST_MODELS} models"));
                }
                self.open = Some((name, Model::default()));
            }
            "place" => {
                if self.things.places.len() >= MOST_PLACES {
                    return Err(format!("a mod has at most {MOST_PLACES} places"));
                }
                let place = place(rest)?;
                if self.place(&place.name).is_some() {
                    return Err(format!("there are two places called {:?}", place.name));
                }
                self.things.places.push(place);
            }
            "use" => {
                let (name, rest) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
                let (metres, words) = rest
                    .trim()
                    .split_once(char::is_whitespace)
                    .ok_or("a use line is: use PLACE METRES WORDS")?;
                let offer = Offer {
                    within_m: number(Some(metres), "how near", OFFERED_WITHIN_M)?,
                    words: shown(words, "what the use control does", LONGEST_OFFER)?,
                };
                match self.place(name) {
                    Some(place) => place.offer = Some(offer),
                    None => return Err(format!("no place before this is called {name:?}")),
                }
            }
            "person" => {
                if self.things.people.len() >= MOST_PEOPLE {
                    return Err(format!(
                        "a mod puts at most {MOST_PEOPLE} people in the world"
                    ));
                }
                let person = person(rest)?;
                if self.person(&person.name).is_some() {
                    return Err(format!("there are two people called {:?}", person.name));
                }
                self.things.people.push(person);
            }
            "says" => {
                let (name, words) = rest
                    .split_once(char::is_whitespace)
                    .ok_or("a says line is: says NAME WORDS")?;
                let words = shown(words, "what somebody says", LONGEST_LINE)?;
                let person = self
                    .person(name)
                    .ok_or_else(|| format!("nobody before this is called {name:?}"))?;
                if person.says.len() >= MOST_LINES {
                    return Err(format!("somebody has at most {MOST_LINES} lines to say"));
                }
                person.says.push(words);
            }
            "character" => {
                let (name, file) = rest
                    .split_once(char::is_whitespace)
                    .ok_or("a character line is: character NAME FILE")?;
                let name = id(Some(name), "a character's name")?;
                let file = file.trim();
                self.named(file, FileKind::Character)?;
                let characters = &mut self.things.characters;
                if characters.iter().any(|it| it.name == name) {
                    return Err(format!("there are two characters called {name:?}"));
                }
                if characters.len() >= MOST_CHARACTERS {
                    return Err(format!("a mod has at most {MOST_CHARACTERS} characters"));
                }
                characters.push(Character {
                    name,
                    file: file.to_owned(),
                });
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn person(&mut self, name: &str) -> Option<&mut Person> {
        self.things.people.iter_mut().find(|it| it.name == name)
    }

    /// Fails unless a file of this name and kind was named before.
    fn named(&self, file: &str, kind: FileKind) -> Result<(), String> {
        match self.things.files.iter().find(|it| it.name == file) {
            Some(note) if note.kind == kind => Ok(()),
            Some(_) => Err(format!(
                "{file} is not {}",
                match kind {
                    FileKind::Model => "a model",
                    FileKind::Picture => "a picture",
                    FileKind::Character => "a character",
                    FileKind::Sound => "a sound",
                }
            )),
            None => Err(format!("no line before this says \"file {file}\"")),
        }
    }

    /// Reads `PLACE FILE METRES [every SECONDS]`.
    fn place_sound(&self, words: &str) -> Result<PlaceSound, String> {
        let mut words = words.split_whitespace();
        let name = words.next().unwrap_or_default();
        let place = self.things.places.iter().position(|it| it.name == name);
        let place = place.ok_or_else(|| format!("no place before this is called {name:?}"))?;
        let file = words.next().ok_or("the sound's file is missing")?;
        self.named(file, FileKind::Sound)?;
        let within_m = number(words.next(), "how far off it is heard", HEARD_M)?;
        let every_s = match words.next() {
            None => None,
            Some("every") => Some(number(words.next(), "how often, in seconds,", EVERY_S)?),
            Some(other) => {
                return Err(format!(
                    "a sound line ends with every SECONDS, not {other:?}"
                ));
            }
        };
        ends(words)?;
        Ok(PlaceSound {
            place,
            file: file.to_owned(),
            within_m,
            every_s,
        })
    }

    fn place(&mut self, name: &str) -> Option<&mut Place> {
        self.things.places.iter_mut().find(|it| it.name == name)
    }

    /// What was read, once it all fits together.
    pub(crate) fn finish(mut self) -> Result<Things, ModError> {
        if let Some((name, _)) = self.open {
            return Err(ModError::whole(format!(
                "the model {name:?} does not end with \"end model\""
            )));
        }
        self.things.map = self.map.finish().map_err(ModError::whole)?;
        let models = &mut self.things.models;
        for name in std::mem::take(&mut self.borrowed) {
            if models.contains_key(&name) {
                return Err(ModError::whole(format!(
                    "the model {name:?} is borrowed, and there is one of its own with that name"
                )));
            }
            // There is nothing to it until the other mod is at hand.
            models.insert(name, Model::default());
        }
        for place in &mut self.things.places {
            let model = models.get(&place.word).or_else(|| kit_model(&place.word));
            let Some(model) = model else {
                return Err(ModError::whole(format!(
                    "the place {:?} is to have {:?}, and no model is called that",
                    place.name, place.word
                )));
            };
            place.model = known_as(&place.word, place.sized, place.color);
            if !models.contains_key(&place.model) {
                let model = model.as_put_up(place.sized as f32, place.color);
                models.insert(place.model.clone(), model);
            }
        }
        let standing = self.things.standing();
        if standing > MOST_STANDING {
            return Err(ModError::whole(format!(
                "{standing} pieces would stand in the world, and at most {MOST_STANDING} may"
            )));
        }
        Ok(self.things)
    }
}

/// What a model that is put up so many times its size and in this colour is called among
/// those of [`Things`]: its own name for one that is as it was made, and else one that no
/// line can give.
fn known_as(word: &str, sized: f64, color: Option<[f32; 3]>) -> String {
    match color {
        None if sized == 1.0 => word.to_owned(),
        None => format!("{word}*{sized}"),
        Some([red, green, blue]) => format!("{word}*{sized}/{red},{green},{blue}"),
    }
}

impl Model {
    /// How many plain pieces it counts for where it stands.
    pub fn weight(&self) -> usize {
        self.pieces.iter().map(Piece::weight).sum()
    }

    /// The same model so many times its size, and with this colour, as linear red, green and
    /// blue, wherever it has its main one: that of its first piece.
    pub fn as_put_up(&self, sized: f32, color: Option<[f32; 3]>) -> Self {
        let mut model = self.clone();
        let main = model.pieces.first().map(|piece| piece.color);
        for piece in &mut model.pieces {
            piece.center *= sized;
            piece.size *= sized;
            if let Some([red, green, blue]) = color.filter(|_| Some(piece.color) == main) {
                piece.color = [red, green, blue, 1.0];
                if piece.light.is_some() {
                    *piece = piece.lit();
                }
            }
        }
        for skin in &mut model.skins {
            skin.at *= sized;
            match &mut skin.shows {
                Shows::Mesh { scale } => *scale *= sized,
                Shows::Picture { size_m, .. } => {
                    *size_m = size_m.map(|side| side * sized);
                }
            }
        }
        model
    }

    /// How far its pieces reach from its foot along each of its own axes, in metres: the
    /// lowest corner and the highest.
    pub fn bounds_m(&self) -> (Vec3, Vec3) {
        let mut low = Vec3::splat(f32::INFINITY);
        let mut high = Vec3::splat(f32::NEG_INFINITY);
        for piece in &self.pieces {
            let half = piece.size * 0.5;
            // How far a turned box reaches along each axis.
            let [x, y, z] = [Vec3::X * half.x, Vec3::Y * half.y, Vec3::Z * half.z]
                .map(|side| piece.rotation.rotate(side).to_array().map(f32::abs));
            let reach = Vec3::new(x[0] + y[0] + z[0], x[1] + y[1] + z[1], x[2] + y[2] + z[2]);
            low = low.min(piece.center - reach);
            high = high.max(piece.center + reach);
        }
        if self.pieces.is_empty() {
            return (Vec3::ZERO, Vec3::ZERO);
        }
        (low, high)
    }
}

fn material(word: &str) -> Result<Material, String> {
    Ok(match word {
        "wood" => Material::Wood,
        "steel" => Material::Steel,
        "aluminium" => Material::Aluminium,
        "concrete" => Material::Concrete,
        "stone" => Material::Masonry,
        "plastic" => Material::Plastic,
        "glass" => Material::Glass,
        "cloth" => Material::Fabric,
        other => {
            return Err(format!(
                "a model is made of wood, steel, aluminium, concrete, stone, plastic, glass or \
                 cloth, not {other:?}"
            ));
        }
    })
}

/// The words of a line, read one after another.
type Words<'a> = std::str::SplitWhitespace<'a>;

fn three(words: &mut Words<'_>, what: &str, range: (f64, f64)) -> Result<[f32; 3], String> {
    let mut values = [0.0; 3];
    for value in &mut values {
        *value = number(words.next(), what, range)? as f32;
    }
    Ok(values)
}

fn middle(words: &mut Words<'_>) -> Result<Vec3, String> {
    let [x, y, z] = three(words, "where its middle is, in metres,", REACH_M)?;
    Ok(Vec3::new(x, y, z))
}

/// Reads `[turn DEGREES] [tilt DEGREES] [lean DEGREES] [lit]` to the end of the
/// line: how something is turned, and whether it is lit where it `may_be`.
fn turned(words: &mut Words<'_>, may_be_lit: bool) -> Result<(Quat, bool), String> {
    let (mut turn, mut tilt, mut lean) = (0.0, 0.0, 0.0);
    let mut lit = false;
    while let Some(word) = words.next() {
        let angle = match word {
            "turn" => &mut turn,
            "tilt" => &mut tilt,
            "lean" => &mut lean,
            "lit" if may_be_lit => {
                lit = true;
                continue;
            }
            other => {
                let or_lit = if may_be_lit {
                    ", lean or lit"
                } else {
                    " or lean"
                };
                return Err(format!(
                    "a line of a model ends with turn, tilt{or_lit}, not {other:?}"
                ));
            }
        };
        *angle = number(words.next(), "an angle in degrees", (-360.0, 360.0))?.to_radians() as f32;
    }
    // Tilted and leaned as it stands, then turned: clockwise from above, as
    // a compass goes.
    let rotation =
        Quat::from_rotation_y(-turn) * Quat::from_rotation_x(tilt) * Quat::from_rotation_z(-lean);
    Ok((rotation, lit))
}

/// Reads `SHAPE X Y Z WIDTH HEIGHT LENGTH` into a piece of no colour yet.
fn shaped(words: &mut Words<'_>) -> Result<Piece, String> {
    let shape = match words.next().ok_or("the shape is missing")? {
        "box" => PieceShape::Box,
        "cylinder" => PieceShape::Drum { top: 1.0 },
        "cone" => PieceShape::Drum { top: 0.0 },
        "roof" => PieceShape::Gable { ridge: 1.0 },
        "dome" => PieceShape::Dome,
        "prism" => PieceShape::Prism {
            sides: number(words.next(), "the number of sides", SIDES)? as u8,
            top: 1.0,
        },
        "pyramid" => PieceShape::Prism {
            sides: number(words.next(), "the number of sides", SIDES)? as u8,
            top: 0.0,
        },
        other => {
            return Err(format!(
                "a piece is a box, cylinder, cone, roof, dome, prism or pyramid, not {other:?}"
            ));
        }
    };
    let middle = middle(words)?;
    let [width, height, length] = three(words, "its size in metres", SIZE_M)?;
    let size = Vec3::new(width, height, length);
    Ok(Piece::new(shape, middle, size, UNSEEN_COLOR))
}

/// Reads `SHAPE X Y Z WIDTH HEIGHT LENGTH RED GREEN BLUE [turn DEGREES]
/// [tilt DEGREES] [lean DEGREES] [lit]`.
fn piece(words: &str) -> Result<Piece, String> {
    let mut words = words.split_whitespace();
    let mut piece = shaped(&mut words)?;
    let [red, green, blue] = three(&mut words, "a share of its colour", (0.0, 1.0))?;
    piece.color = [red, green, blue, 1.0];
    let (rotation, lit) = turned(&mut words, true)?;
    let piece = piece.turned(rotation);
    Ok(if lit { piece.lit() } else { piece })
}

/// Reads `WORD X Y Z RED GREEN BLUE [turn DEGREES] [tilt DEGREES] [lean DEGREES] [lit]`: a
/// model of the library in its own size, its foot at the place.
fn prop(words: &str) -> Result<Piece, String> {
    let mut words = words.split_whitespace();
    let word = words.next().ok_or("the word for the model is missing")?;
    let prop =
        Prop::from_word(word).ok_or_else(|| format!("the game has no model it calls {word:?}"))?;
    let at = middle(&mut words)?;
    let [red, green, blue] = three(&mut words, "a share of its colour", (0.0, 1.0))?;
    let (rotation, lit) = turned(&mut words, true)?;
    let piece = Piece::prop(prop, at, rotation, [red, green, blue, 1.0]);
    Ok(if lit { piece.lit() } else { piece })
}

/// Reads `SHAPE X Y Z WIDTH HEIGHT LENGTH [turn DEGREES] [tilt DEGREES]
/// [lean DEGREES]`.
fn solid(words: &str) -> Result<Piece, String> {
    let mut words = words.split_whitespace();
    let piece = shaped(&mut words)?;
    Ok(piece.turned(turned(&mut words, false)?.0))
}

/// Reads `FILE X Y Z SCALE [turn DEGREES] [tilt DEGREES] [lean DEGREES]`.
fn mesh(words: &str) -> Result<Skin, String> {
    let mut words = words.split_whitespace();
    let file = words.next().ok_or("the model's file is missing")?;
    let [x, y, z] = three(&mut words, "where its origin is, in metres,", REACH_M)?;
    let scale = number(words.next(), "how many times its size", SCALE)? as f32;
    Ok(Skin {
        file: file.to_owned(),
        at: Vec3::new(x, y, z),
        rotation: turned(&mut words, false)?.0,
        shows: Shows::Mesh { scale },
    })
}

/// Reads `FILE X Y Z WIDTH HEIGHT [turn DEGREES] [tilt DEGREES]
/// [lean DEGREES] [lit]`.
fn picture(words: &str) -> Result<Skin, String> {
    let mut words = words.split_whitespace();
    let file = words.next().ok_or("the picture's file is missing")?;
    let at = middle(&mut words)?;
    let mut side = || number(words.next(), "its size in metres", SIZE_M);
    let size_m = [side()? as f32, side()? as f32];
    let (rotation, lit) = turned(&mut words, true)?;
    Ok(Skin {
        file: file.to_owned(),
        at,
        rotation,
        shows: Shows::Picture { size_m, lit },
    })
}

/// Where something is, in degrees north and east, as `LATITUDE LONGITUDE` says.
pub(crate) fn place_deg(words: &mut Words<'_>) -> Result<(f64, f64), String> {
    Ok((
        number(words.next(), "the latitude in degrees", (-85.0, 85.0))?,
        number(words.next(), "the longitude in degrees", (-180.0, 180.0))?,
    ))
}

/// Where something is and the way it faces, as `LATITUDE LONGITUDE FACING` says.
pub(crate) fn stands(words: &mut Words<'_>) -> Result<((f64, f64), f64), String> {
    let at_deg = place_deg(words)?;
    let facing = "the way it faces, in degrees,";
    Ok((at_deg, number(words.next(), facing, (-360.0, 360.0))?))
}

fn raised(words: &mut Words<'_>) -> Result<f64, String> {
    number(words.next(), "how far it is raised, in metres,", RAISED_M)
}

/// Reads `NAME MODEL LATITUDE LONGITUDE FACING [raised METRES] [sized TIMES]
/// [coloured RED GREEN BLUE]`.
fn place(words: &str) -> Result<Place, String> {
    let mut words = words.split_whitespace();
    let name = id(words.next(), "the place's name")?;
    let word = id(words.next(), "the model's name")?;
    let (at_deg, facing_deg) = stands(&mut words)?;
    let mut place = Place {
        name,
        model: word.clone(),
        word,
        sized: 1.0,
        color: None,
        at_deg,
        facing_deg,
        raised_m: 0.0,
        offer: None,
    };
    while let Some(word) = words.next() {
        match word {
            "raised" => place.raised_m = raised(&mut words)?,
            "sized" => place.sized = number(words.next(), "how many times its size", SIZED)?,
            "coloured" => {
                place.color = Some(three(&mut words, "a share of its colour", (0.0, 1.0))?);
            }
            other => {
                return Err(format!(
                    "a place ends with raised METRES, sized TIMES or coloured RED GREEN BLUE, \
                     not {other:?}"
                ));
            }
        }
    }
    Ok(place)
}

/// Reads `NAME LATITUDE LONGITUDE FACING [raised METRES] [looks NUMBER]
/// [stands|sits|dances|plays]`.
fn person(words: &str) -> Result<Person, String> {
    let mut words = words.split_whitespace();
    let name = id(words.next(), "somebody's name")?;
    let (at_deg, facing_deg) = stands(&mut words)?;
    let mut person = Person {
        name,
        at_deg,
        facing_deg,
        raised_m: 0.0,
        does: Does::default(),
        looks: 0,
        says: Vec::new(),
    };
    while let Some(word) = words.next() {
        match word {
            "raised" => person.raised_m = raised(&mut words)?,
            "looks" => {
                let number = words.next().and_then(|word| word.parse().ok());
                person.looks = number.ok_or("looks takes a whole number")?;
            }
            other => {
                person.does = Does::from_word(other).ok_or_else(|| {
                    let all = Does::ALL.map(Does::word).join(", ");
                    format!("a person ends with raised METRES, looks NUMBER, {all}, not {other:?}")
                })?;
            }
        }
    }
    Ok(person)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAMP: &str = "\
model ramp
made-of wood
piece box 0 0.5 0 3 0.1 4 0.6 0.4 0.2 tilt 15
piece cylinder 1 1 1 0.1 2 0.1 1 1 1 lit
end model
place first ramp 34.01 -118.49 90
use first 3 have a go
place second ramp 34.02 -118.49 -45 raised 2.5
";

    #[test]
    fn models_and_places_read() {
        let things = Things::parse(RAMP).unwrap();
        let ramp = &things.models["ramp"];
        assert_eq!(ramp.made_of, Some(Material::Wood));
        assert_eq!(ramp.pieces.len(), 2);
        assert!(ramp.pieces[1].light.is_some());
        // Tilted up, its far end, which is its front, is the higher one.
        let front = ramp.pieces[0].rotation.rotate(-Vec3::Z);
        assert!(front.y > 0.2 && front.z < 0.0, "{front:?}");
        let offer = things.places[0].offer.as_ref().unwrap();
        assert_eq!((offer.within_m, offer.words.as_str()), (3.0, "have a go"));
        assert_eq!(things.places[1].raised_m, 2.5);
    }

    #[test]
    fn a_model_is_dressed_in_files() {
        let text = "\
file stall.glb
file poster.png
file tune.ogg a barrel organ plays
model stall
solid box 0 1 0 2 2 1 turn 45
mesh stall.glb 0 0.1 0 0.5 turn 90
picture poster.png 0 1 -0.6 0.8 1.2 lit
end model
place one stall 34 -118 0
sound one tune.ogg 40
sound one tune.ogg 12 every 30
";
        let things = Things::parse(text).unwrap();
        let stall = &things.models["stall"];
        assert_eq!(stall.unseen, BTreeSet::from([0]));
        assert_eq!(stall.skins[0].shows, Shows::Mesh { scale: 0.5 });
        let to = stall.skins[0].rotation.rotate(-Vec3::Z);
        assert!((to - Vec3::X).length() < 1e-5, "{to:?}");
        let lit = Shows::Picture {
            size_m: [0.8, 1.2],
            lit: true,
        };
        assert_eq!(stall.skins[1].shows, lit);
        assert_eq!(things.files[2].words, "a barrel organ plays");
        let every: Vec<Option<f64>> = things.sounds.iter().map(|it| it.every_s).collect();
        assert_eq!(every, [None, Some(30.0)]);
        for (line, word) in [
            ("file tune.ogg", "twice"),
            ("sound two tune.ogg 40", "no place"),
            ("sound one poster.png 40", "not a sound"),
            ("sound one tune.ogg 4000", "how far"),
            ("sound one tune.ogg 40 every 0", "how often"),
            ("model b\nmesh other.glb 0 0 0 1", "no line before"),
            ("model b\nmesh poster.png 0 0 0 1", "not a model"),
            ("model b\nmesh stall.glb 0 0 0 0", "size"),
            ("model b\nmesh stall.glb 0 0 0 1 lit", "lit"),
            ("model b\npicture stall.glb 0 0 0 1 1", "not a picture"),
            ("model b\nsolid box 0 0 0 1 1 1\nend model", "to be seen"),
        ] {
            let error = Things::parse(&format!("{text}{line}\n")).unwrap_err();
            assert!(error.reason.contains(word), "{line:?}: {error}");
        }
    }

    #[test]
    fn a_place_may_have_another_size_and_colour() {
        let text = format!(
            "{RAMP}place third ramp 34 -118 0 sized 2 coloured 0 0 1 raised 1\n\
             place fourth ramp 34 -118 5 coloured 0 0 1 sized 2\n"
        );
        let things = Things::parse(&text).unwrap();
        let [first, .., third, fourth] = &things.places[..] else {
            panic!("{:?}", things.places);
        };
        assert_eq!(
            (first.word.as_str(), first.model.as_str()),
            ("ramp", "ramp")
        );
        assert_eq!((third.word.as_str(), third.raised_m), ("ramp", 1.0));
        assert_eq!(third.model, fourth.model);
        assert_eq!(things.models.len(), 2);
        let (own, other) = (&things.models["ramp"], &things.models[&third.model]);
        assert_eq!(other.pieces[0].size, own.pieces[0].size * 2.0);
        assert_eq!(other.pieces[0].color, [0.0, 0.0, 1.0, 1.0]);
        assert_eq!(other.pieces[1].color, own.pieces[1].color);
        assert_eq!(Things::parse(&text).unwrap(), things);
    }

    #[test]
    fn people_stand_about_and_have_something_to_say() {
        let text = "person old-joe 34 -118 90 sits raised 0.4 looks 7\n\
                    says old-joe Good morning, you.\nsays old-joe Mind the step.\n\
                    person rosa 34 -118 0\n";
        let things = Things::parse(text).unwrap();
        let joe = &things.people[0];
        assert_eq!(joe.shown_name(), "Old joe");
        assert_eq!((joe.does, joe.looks, joe.raised_m), (Does::Sits, 7, 0.4));
        assert_eq!(joe.says, ["Good morning, you.", "Mind the step."]);
        assert_eq!(things.people[1].does, Does::Stands);
        for (line, word) in [
            ("person rosa 34 -118 0", "two people"),
            ("person ann 34 -118 0 flies", "stands, sits"),
            ("person ann 34 -118 0 looks red", "whole number"),
            ("says bob Hello.", "nobody"),
            ("says rosa", "says NAME"),
        ] {
            let error = Things::parse(&format!("{text}{line}\n")).unwrap_err();
            assert!(error.reason.contains(word), "{line:?}: {error}");
        }
    }

    #[test]
    fn how_far_a_model_reaches_takes_in_how_its_pieces_are_turned() {
        let things = Things::parse(
            "model a\npiece box 0 1 0 2 1 4 0 0 0 turn 90\nend model\nplace b a 0 0 0",
        )
        .unwrap();
        let (low, high) = things.models["a"].bounds_m();
        assert!(
            (low - Vec3::new(-2.0, 0.5, -1.0)).length() < 1e-5,
            "{low:?}"
        );
        assert!(
            (high - Vec3::new(2.0, 1.5, 1.0)).length() < 1e-5,
            "{high:?}"
        );
    }

    #[test]
    fn a_piece_turns_as_a_compass_does() {
        let east = piece("box 0 0 0 1 1 1 0 0 0 turn 90").unwrap();
        let front = east.rotation.rotate(-Vec3::Z);
        assert!((front - Vec3::X).length() < 1e-5, "{front:?}");
        let right_side_down = piece("box 0 0 0 1 1 1 0 0 0 lean 30").unwrap();
        assert!(right_side_down.rotation.rotate(Vec3::X).y < -0.4);
    }

    #[test]
    fn mistakes_are_refused_with_their_line() {
        for (text, line, word) in [
            ("model a\npiece box 0 0 0 1 1 1 0 0", 2, "colour"),
            ("model a\npiece ball 0 0 0 1 1 1 0 0 0", 2, "ball"),
            ("model a\npiece box 0 0 0 1 1 1e9 0 0 0", 2, "size"),
            ("model a\npiece box 0 nan 0 1 1 1 0 0 0", 2, "middle"),
            ("model a\npiece prism 2 0 0 0 1 1 1 0 0 0", 2, "sides"),
            ("model a\nend model", 2, "no pieces"),
            ("model a\nplace b a 1 1 1", 2, "piece"),
            ("model a\npiece box 0 0 0 1 1 1 0 0 0", 0, "does not end"),
            ("model A", 1, "name"),
            ("place b a 34 -118 0", 0, "no model"),
            ("place b a 95 -118 0", 1, "latitude"),
            ("use b 2 look", 1, "no place"),
            ("tick 1", 1, "not a line"),
        ] {
            let error = Things::parse(text).unwrap_err();
            assert_eq!(error.line, line, "{text:?}: {error}");
            assert!(error.reason.contains(word), "{text:?}: {error}");
        }
    }

    #[test]
    fn characters_are_named_and_come_from_their_files() {
        let text = "file cat.vrm\nfile sign.ktx2\ncharacter sea-cat cat.vrm\n";
        let things = Things::parse(text).unwrap();
        assert_eq!(things.characters[0].shown_name(), "Sea cat");
        assert_eq!(things.characters[0].file, "cat.vrm");
        for (more, why) in [
            ("character other sign.ktx2", "not a character"),
            ("character other dog.vrm", "no line before"),
            ("character sea-cat cat.vrm", "two characters"),
            ("character other", "NAME FILE"),
            ("model a\nmesh cat.vrm 0 0 0 1\nend model", "not a model"),
        ] {
            let error = Things::parse(&format!("{text}{more}\n")).unwrap_err();
            assert!(error.reason.contains(why), "{more:?}: {error}");
        }
        let many: String = (1..=MOST_CHARACTERS)
            .map(|number| format!("character c{number} cat.vrm\n"))
            .collect();
        assert!(Things::parse(&format!("{text}{many}")).is_err());
    }

    #[test]
    fn there_is_an_end_to_how_much_there_can_be() {
        let mut text = "model a\n".to_owned();
        for _ in 0..MOST_PIECES {
            text.push_str("piece box 0 0 0 1 1 1 0 0 0\n");
        }
        let one_more = format!("{text}piece box 0 0 0 1 1 1 0 0 0\nend model\n");
        assert!(Things::parse(&one_more).unwrap_err().reason.contains("512"));
        text.push_str("end model\n");
        for place in 0..17 {
            text.push_str(&format!("place p{place} a 34 -118 0\n"));
        }
        let error = Things::parse(&text).unwrap_err();
        assert!(error.reason.contains("8704"), "{error}");
        let lamp = |red: usize| format!("piece box 0 0 0 1 1 1 0.{red} 0 0 lit\n");
        let lamps: String = (0..=MOST_LIGHTS).map(lamp).collect();
        let error = Things::parse(&format!("model a\n{lamps}end model\n")).unwrap_err();
        assert!(error.reason.contains("colours"), "{error}");
        let long = "#".repeat(MOST_THINGS_BYTES + 1);
        assert!(Things::parse(&long).is_err());
    }
}
