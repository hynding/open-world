//! Models made of simple solids, and where they stand.

use crate::ModError;
use crate::words::{ends, id, number, shown};
use ow_assembly::{Piece, PieceShape};
use ow_destruction::Material;
use ow_math::{Quat, Vec3};
use std::collections::BTreeMap;

/// The most text that models and places may take in one mod, in bytes.
pub const MOST_THINGS_BYTES: usize = 64 * 1024;
/// The most models in one mod.
pub const MOST_MODELS: usize = 32;
/// The most pieces in one model.
pub const MOST_PIECES: usize = 512;
/// The most places in one mod.
pub const MOST_PLACES: usize = 64;
/// The most pieces that stand in the world for all mods together, counting a
/// model again wherever it stands.
pub const MOST_STANDING: usize = 8_192;

/// The most colours that the lit pieces of a model shine in. Each is drawn
/// by itself.
const MOST_LIGHTS: usize = 8;

/// How far from its foot a model may reach along each axis, in metres.
const REACH_M: (f64, f64) = (-100.0, 100.0);
/// How large a piece may be along each axis, in metres.
const SIZE_M: (f64, f64) = (0.01, 100.0);
/// How high over the ground something may be put, in metres; a little under
/// it for a footing.
const RAISED_M: (f64, f64) = (-5.0, 400.0);
/// How near the use control may be offered, in metres.
const OFFERED_WITHIN_M: (f64, f64) = (1.0, 12.0);
/// The longest thing the use control may be said to do, in characters.
const LONGEST_OFFER: usize = 60;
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
    /// The name of the model that stands there.
    pub model: String,
    /// Where: degrees north and degrees east.
    pub at_deg: (f64, f64),
    /// The compass direction its front looks, in degrees.
    pub facing_deg: f64,
    /// How far over the ground its foot is, in metres.
    pub raised_m: f64,
    /// What the use control does there, if anything.
    pub offer: Option<Offer>,
}

/// The models of a mod and the places they stand at: all of it that has to
/// be known to draw it.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Things {
    /// The models, by name.
    pub models: BTreeMap<String, Model>,
    /// Where they stand, in the order they were written.
    pub places: Vec<Place>,
}

impl Things {
    /// How many pieces stand in the world, counting a model again wherever it
    /// stands.
    pub fn standing(&self) -> usize {
        let models = self
            .places
            .iter()
            .filter_map(|it| self.models.get(&it.model));
        models.map(|model| model.pieces.len()).sum()
    }

    /// Reads models and places from text: the `model`, `place` and `use`
    /// lines of a mod.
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
}

impl ThingsReader {
    /// Takes a line. Gives false for one that is not about models or places.
    pub(crate) fn takes(&mut self, line: &str) -> Result<bool, String> {
        let (word, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let rest = rest.trim();
        if let Some((name, model)) = &mut self.open {
            match word {
                "piece" => {
                    if model.pieces.len() >= MOST_PIECES {
                        return Err(format!("a model has at most {MOST_PIECES} pieces"));
                    }
                    model.pieces.push(piece(rest)?);
                }
                "made-of" => model.made_of = Some(material(rest)?),
                "end" => {
                    if rest != "model" {
                        return Err(format!("the model {name:?} ends with \"end model\""));
                    }
                    if model.pieces.is_empty() {
                        return Err(format!("the model {name:?} has no pieces"));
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
                        "a model has piece and made-of lines and ends with \"end model\", \
                         not {other:?}"
                    ));
                }
            }
            return Ok(true);
        }
        match word {
            "model" => {
                let name = id(Some(rest), "a model's name")?;
                if self.things.models.contains_key(&name) {
                    return Err(format!("there are two models called {name:?}"));
                }
                if self.things.models.len() >= MOST_MODELS {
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
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn place(&mut self, name: &str) -> Option<&mut Place> {
        self.things.places.iter_mut().find(|it| it.name == name)
    }

    /// What was read, once it all fits together.
    pub(crate) fn finish(self) -> Result<Things, ModError> {
        if let Some((name, _)) = self.open {
            return Err(ModError::whole(format!(
                "the model {name:?} does not end with \"end model\""
            )));
        }
        let models = &self.things.models;
        if let Some(place) = (self.things.places.iter()).find(|it| !models.contains_key(&it.model))
        {
            return Err(ModError::whole(format!(
                "the place {:?} is to have {:?}, and no model is called that",
                place.name, place.model
            )));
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

/// Reads `SHAPE X Y Z WIDTH HEIGHT LENGTH RED GREEN BLUE [turn DEGREES]
/// [tilt DEGREES] [lean DEGREES] [lit]`.
fn piece(words: &str) -> Result<Piece, String> {
    let mut words = words.split_whitespace();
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
    let mut three = |what: &str, range| -> Result<[f32; 3], String> {
        let mut values = [0.0; 3];
        for value in &mut values {
            *value = number(words.next(), what, range)? as f32;
        }
        Ok(values)
    };
    let [x, y, z] = three("where its middle is, in metres,", REACH_M)?;
    let [width, height, length] = three("its size in metres", SIZE_M)?;
    let [red, green, blue] = three("a share of its colour", (0.0, 1.0))?;
    let mut piece = Piece::new(
        shape,
        Vec3::new(x, y, z),
        Vec3::new(width, height, length),
        [red, green, blue, 1.0],
    );
    let (mut turn, mut tilt, mut lean) = (0.0, 0.0, 0.0);
    let mut lit = false;
    while let Some(word) = words.next() {
        let angle = match word {
            "turn" => &mut turn,
            "tilt" => &mut tilt,
            "lean" => &mut lean,
            "lit" => {
                lit = true;
                continue;
            }
            other => {
                return Err(format!(
                    "after its colour a piece may say turn, tilt, lean or lit, not {other:?}"
                ));
            }
        };
        *angle = number(words.next(), "an angle in degrees", (-360.0, 360.0))?.to_radians() as f32;
    }
    // Tilted and leaned as it stands, then turned: clockwise from above, as
    // a compass goes.
    piece = piece.turned(
        Quat::from_rotation_y(-turn) * Quat::from_rotation_x(tilt) * Quat::from_rotation_z(-lean),
    );
    Ok(if lit { piece.lit() } else { piece })
}

/// Reads `NAME MODEL LATITUDE LONGITUDE FACING [raised METRES]`.
fn place(words: &str) -> Result<Place, String> {
    let mut words = words.split_whitespace();
    let place = Place {
        name: id(words.next(), "the place's name")?,
        model: id(words.next(), "the model's name")?,
        at_deg: (
            number(words.next(), "the latitude in degrees", (-85.0, 85.0))?,
            number(words.next(), "the longitude in degrees", (-180.0, 180.0))?,
        ),
        facing_deg: number(
            words.next(),
            "the way it faces, in degrees,",
            (-360.0, 360.0),
        )?,
        raised_m: match words.next() {
            None => 0.0,
            Some("raised") => number(words.next(), "how far it is raised, in metres,", RAISED_M)?,
            Some(other) => return Err(format!("a place ends with raised METRES, not {other:?}")),
        },
        offer: None,
    };
    ends(words)?;
    Ok(place)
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
