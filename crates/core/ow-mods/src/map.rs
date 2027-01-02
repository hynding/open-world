//! The lines of a mod that change the map: what of it is taken away, and what of its kind is
//! put down.

use crate::things::{place_deg, stands};
use crate::words::{ends, number};
use ow_built::{
    Added, Changes, FittingKind, GeoPoint, Inside, MOST_CORNERS, MOST_INSIDE, MapThing,
    OUTLINE_REACHES_M, Purpose, Roof, Shell, Style, Taken, TakenKind, TreeSpecies,
};
use ow_math::polygon::signed_area_m2;
use std::fmt::Write;
use std::str::SplitWhitespace;
use std::sync::Arc;

/// The most things of the map that one mod takes away.
pub const MOST_TAKEN: usize = 200;
/// The most that one puts down.
pub const MOST_ADDED: usize = 100;
/// The most text that these lines may take in a place somebody lays out, in bytes: there has to
/// be room for the rest of it.
pub(crate) const MOST_MAP_BYTES: usize = 32 * 1024;

/// How high the foot of something may be, in metres above the ellipsoid.
const BASE_M: (f64, f64) = (-500.0, 9_000.0);
/// How high a building, a tree and the lamp of a light may be, in metres.
const BUILDING_TALL_M: (f64, f64) = (0.5, 900.0);
const TREE_TALL_M: (f64, f64) = (0.3, 120.0);
const LIGHT_TALL_M: (f64, f64) = (1.0, 60.0);
/// How far a roof rises above the walls, and a crown reaches from the trunk, in metres.
const ROOF_RISES_M: (f64, f64) = (0.0, 100.0);
const CROWN_M: (f64, f64) = (0.1, 40.0);
/// How far over the foot of a building the ground is at a corner, and the floor of a shop, in
/// metres.
const OVER_FOOT_M: (f64, f64) = (-100.0, 300.0);
const REACH_M: (f64, f64) = (-OUTLINE_REACHES_M, OUTLINE_REACHES_M);
const CHANNEL: (f64, f64) = (0.0, 255.0);
const ANY_NUMBER: (f64, f64) = (0.0, u32::MAX as f64);
/// The least ground a building stands on, in square metres.
const LEAST_GROUND_M2: f64 = 1.0;

/// To how many parts of a metre lengths are written: outlines to a millimetre, so that a
/// building stands where it did, and the rest to a centimetre.
const FINE: f64 = 1_000.0;
const COARSE: f64 = 100.0;

fn to_parts(value: f64, parts: f64) -> f64 {
    // Without the sign that zero has from below.
    (value * parts).round() / parts + 0.0
}

fn coarse(value: f32) -> f32 {
    to_parts(value.into(), COARSE) as f32
}

/// The height of a foot as it is written down.
pub(crate) fn tidy_base_m(base_m: f64) -> f64 {
    to_parts(base_m.clamp(BASE_M.0, BASE_M.1), COARSE)
}

fn tidy_shell(shell: &Shell) -> Shell {
    let mut tidy = shell.clone();
    for (east, north) in &mut tidy.outline_m {
        (*east, *north) = (to_parts(*east, FINE), to_parts(*north, FINE));
    }
    tidy.ground_m
        .iter_mut()
        .for_each(|height| *height = coarse(*height));
    if tidy.ground_m.len() != tidy.outline_m.len() || tidy.ground_m.iter().all(|it| *it == 0.0) {
        tidy.ground_m.clear();
    }
    tidy.height_m = coarse(tidy.height_m);
    tidy.roof_height_m = coarse(tidy.roof_height_m);
    for inside in &mut tidy.inside {
        inside.along = to_parts(inside.along.into(), FINE) as f32;
        inside.floor_m = coarse(inside.floor_m);
    }
    tidy
}

/// Something of the map with its numbers as they are written down.
pub(crate) fn tidied(thing: MapThing) -> MapThing {
    let within = |value: f32, (least, most): (f64, f64)| {
        coarse((f64::from(value)).clamp(least, most) as f32)
    };
    match thing {
        MapThing::Building(shell) => {
            let tidy = tidy_shell(&shell);
            // One that is as it was needs no copy.
            MapThing::Building(if tidy == *shell {
                shell
            } else {
                Arc::new(tidy)
            })
        }
        MapThing::Tree {
            species,
            height_m,
            crown_m,
        } => MapThing::Tree {
            species,
            height_m: within(height_m, TREE_TALL_M),
            crown_m: within(crown_m, CROWN_M),
        },
        MapThing::Light { height_m, charges } => MapThing::Light {
            height_m: within(height_m, LIGHT_TALL_M),
            charges,
        },
        thing @ MapThing::Fitting { .. } => thing,
    }
}

/// Writes the line that takes something of the map away.
pub(crate) fn write_taken(text: &mut String, kind: TakenKind, (north, east): (f64, f64)) {
    // Writing to a string cannot fail.
    let _ = writeln!(text, "without {} {north} {east}", kind.word());
}

/// Writes the lines that put something down, `at` being its place and facing as written.
pub(crate) fn write_added(text: &mut String, thing: &MapThing, at: &str, base_m: f64) {
    let _ = match thing {
        MapThing::Tree {
            species,
            height_m,
            crown_m,
        } => {
            let species = species.name().replace(' ', "-");
            writeln!(
                text,
                "tree {species} {at} base {base_m} tall {height_m} wide {crown_m}"
            )
        }
        MapThing::Light { height_m, charges } => {
            let charges = if *charges { " charges" } else { "" };
            writeln!(text, "light {at} base {base_m} tall {height_m}{charges}")
        }
        MapThing::Fitting { kind, like } => {
            let word = TakenKind::Fitting(*kind).word();
            writeln!(text, "street {word} {at} base {base_m} like {like}")
        }
        MapThing::Building(shell) => write_shell(text, shell, at, base_m),
    };
}

fn write_shell(text: &mut String, shell: &Shell, at: &str, base_m: f64) -> std::fmt::Result {
    let [red, green, blue] = shell.wall_color;
    let [top_red, top_green, top_blue] = shell.roof_color;
    writeln!(
        text,
        "building {at} base {base_m} tall {} roof {} {} walls {red} {green} {blue} \
         top {top_red} {top_green} {top_blue} for {} style {}",
        shell.height_m,
        shell.roof.word(),
        shell.roof_height_m,
        shell.purpose.word(),
        shell.style.name().replace(' ', "-"),
    )?;
    for (index, (east, north)) in shell.outline_m.iter().enumerate() {
        let ground_m = shell.ground_m.get(index).copied().unwrap_or(0.0);
        writeln!(text, "corner {east} {north} {ground_m}")?;
    }
    for it in &shell.inside {
        writeln!(
            text,
            "inside {} {} {} {} {}",
            it.edge, it.along, it.floor_m, it.kind, it.seed
        )?;
    }
    writeln!(text, "end building")
}

type Words<'a> = SplitWhitespace<'a>;

/// Fails unless the next word is this one.
fn says(words: &mut Words<'_>, word: &str) -> Result<(), String> {
    match words.next() {
        Some(said) if said == word => Ok(()),
        said => Err(format!("{word:?} comes here, not {:?}", said.unwrap_or(""))),
    }
}

/// Reads `WORD NUMBER`.
fn named(words: &mut Words<'_>, word: &str, what: &str, range: (f64, f64)) -> Result<f64, String> {
    says(words, word)?;
    number(words.next(), what, range)
}

fn whole(word: Option<&str>, what: &str, range: (f64, f64)) -> Result<f64, String> {
    let value = number(word, what, range)?;
    if value.fract() == 0.0 {
        Ok(value)
    } else {
        Err(format!("{what} is a whole number, not {value}"))
    }
}

fn color(words: &mut Words<'_>, word: &str) -> Result<[u8; 3], String> {
    says(words, word)?;
    let mut color = [0; 3];
    for channel in &mut color {
        *channel = whole(words.next(), "a share of its colour", CHANNEL)? as u8;
    }
    Ok(color)
}

/// What a word stands for, or that it stands for nothing.
fn known<T>(
    word: Option<&str>,
    what: &str,
    find: impl FnOnce(&str) -> Option<T>,
) -> Result<T, String> {
    let word = word.ok_or_else(|| format!("{what} is missing"))?;
    find(word).ok_or_else(|| format!("there is no {what} called {word:?}"))
}

/// Reads [`Changes`] a line at a time.
#[derive(Debug, Default)]
pub(crate) struct MapReader {
    changes: Changes,
    /// The building whose lines are being read.
    open: Option<(Added, Shell)>,
}

impl MapReader {
    /// Takes a line, given as its first word and the rest. Gives false for one that is not
    /// about the map.
    pub(crate) fn takes(&mut self, word: &str, rest: &str) -> Result<bool, String> {
        let mut words = rest.split_whitespace();
        let words = &mut words;
        if let Some((_, shell)) = &mut self.open {
            match word {
                "corner" => {
                    if shell.outline_m.len() >= MOST_CORNERS {
                        return Err(format!("a building has at most {MOST_CORNERS} corners"));
                    }
                    let mut reach =
                        || number(words.next(), "how far a corner is, in metres,", REACH_M);
                    shell.outline_m.push((reach()?, reach()?));
                    let ground_m = number(words.next(), "the ground there", OVER_FOOT_M)?;
                    shell.ground_m.push(ground_m as f32);
                }
                "inside" => {
                    if shell.inside.len() >= MOST_INSIDE {
                        return Err(format!("a building has at most {MOST_INSIDE} inside lines"));
                    }
                    let edges = (0.0, MOST_CORNERS as f64);
                    shell.inside.push(Inside {
                        edge: whole(words.next(), "the wall of the door", edges)? as u16,
                        along: number(words.next(), "how far along the door is", (0.0, 1.0))?
                            as f32,
                        floor_m: number(words.next(), "how high the floor is", OVER_FOOT_M)? as f32,
                        kind: whole(words.next(), "what kind of place it is", CHANNEL)? as u8,
                        seed: whole(words.next(), "its number", ANY_NUMBER)? as u32,
                    });
                }
                "end" => {
                    says(words, "building")?;
                    self.close()?;
                }
                other => {
                    return Err(format!(
                        "a building has corner and inside lines and ends with \
                         \"end building\", not {other:?}"
                    ));
                }
            }
            ends(words)?;
            return Ok(true);
        }
        if word == "without" {
            let kind = known(words.next(), "thing of the map", TakenKind::from_word)?;
            if self.changes.taken.len() >= MOST_TAKEN {
                return Err(format!(
                    "a mod takes at most {MOST_TAKEN} things of the map away"
                ));
            }
            let (north, east) = place_deg(words)?;
            ends(words)?;
            self.changes.taken.push(Taken {
                kind,
                at: GeoPoint::new(east, north),
            });
            return Ok(true);
        }
        let kind =
            match word {
                "tree" => Some(known(words.next(), "tree", |word| {
                    let mut all = TreeSpecies::ALL.into_iter();
                    let found = all.find(|it| it.name().replace(' ', "-") == word);
                    found.map(Kind::Tree)
                })?),
                "street" => Some(known(words.next(), "thing along a street", |word| {
                    match TakenKind::from_word(word)? {
                        TakenKind::Fitting(kind) => Some(Kind::Fitting(kind)),
                        _ => None,
                    }
                })?),
                "light" => Some(Kind::Light),
                "building" => Some(Kind::Building),
                _ => None,
            };
        let Some(kind) = kind else {
            return Ok(false);
        };
        if self.changes.added.len() >= MOST_ADDED {
            return Err(format!(
                "a mod puts down at most {MOST_ADDED} trees, lights, things of the street and \
                 buildings"
            ));
        }
        let ((north, east), facing_deg) = stands(words)?;
        let base_m = named(words, "base", "the height of its foot", BASE_M)?;
        let tall = "how tall it is, in metres,";
        let mut added = Added {
            thing: MapThing::Light {
                height_m: 0.0,
                charges: false,
            },
            at: GeoPoint::new(east, north),
            base_m,
            facing_rad: facing_deg.to_radians(),
        };
        added.thing = match kind {
            Kind::Tree(species) => MapThing::Tree {
                species,
                height_m: named(words, "tall", tall, TREE_TALL_M)? as f32,
                crown_m: named(words, "wide", "how wide its crown is", CROWN_M)? as f32,
            },
            Kind::Light => MapThing::Light {
                height_m: named(words, "tall", tall, LIGHT_TALL_M)? as f32,
                charges: match words.next() {
                    None => false,
                    Some("charges") => true,
                    Some(other) => {
                        return Err(format!("a light line ends with \"charges\", not {other:?}"));
                    }
                },
            },
            Kind::Fitting(kind) => {
                says(words, "like")?;
                let like = whole(words.next(), "the number it looks like", ANY_NUMBER)? as u32;
                MapThing::Fitting { kind, like }
            }
            Kind::Building => {
                let shell = shell(words)?;
                ends(words)?;
                self.open = Some((added, shell));
                return Ok(true);
            }
        };
        ends(words)?;
        self.changes.added.push(added);
        Ok(true)
    }

    /// The building that was open is whole.
    fn close(&mut self) -> Result<(), String> {
        let Some((mut added, mut shell)) = self.open.take() else {
            return Ok(());
        };
        if shell.outline_m.len() < 3 || signed_area_m2(&shell.outline_m).abs() < LEAST_GROUND_M2 {
            return Err("the corners of a building go round no ground".to_owned());
        }
        let is_wall = |inside: &Inside| usize::from(inside.edge) < shell.outline_m.len();
        if !shell.inside.iter().all(is_wall) {
            return Err("a building has a door in a wall that is not there".to_owned());
        }
        if shell.ground_m.iter().all(|height| *height == 0.0) {
            shell.ground_m.clear();
        }
        added.thing = MapThing::Building(Arc::new(shell));
        self.changes.added.push(added);
        Ok(())
    }

    /// What was read, once all of it is.
    pub(crate) fn finish(self) -> Result<Changes, String> {
        match self.open {
            Some(_) => Err("a building does not end with \"end building\"".to_owned()),
            None => Ok(self.changes),
        }
    }
}

/// What a line puts down.
enum Kind {
    Building,
    Tree(TreeSpecies),
    Light,
    Fitting(FittingKind),
}

/// Reads `tall H roof KIND RISES walls R G B top R G B for PURPOSE style STYLE`.
fn shell(words: &mut Words<'_>) -> Result<Shell, String> {
    let height_m = named(words, "tall", "how high its walls are", BUILDING_TALL_M)? as f32;
    says(words, "roof")?;
    let roof = known(words.next(), "roof", |word| {
        Roof::from_word(word).filter(|roof| *roof != Roof::Deck)
    })?;
    Ok(Shell {
        height_m,
        roof,
        roof_height_m: number(words.next(), "how far its roof rises", ROOF_RISES_M)? as f32,
        wall_color: color(words, "walls")?,
        roof_color: color(words, "top")?,
        purpose: {
            says(words, "for")?;
            known(words.next(), "use of a building", Purpose::from_word)?
        },
        style: {
            says(words, "style")?;
            known(words.next(), "style", |word| {
                (Style::ALL.into_iter()).find(|it| it.name().replace(' ', "-") == word)
            })?
        },
        outline_m: Vec::new(),
        ground_m: Vec::new(),
        inside: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Things;

    const HUT: &str = "building 34.01 -118.49 12.5 base -3.25 tall 6 roof gabled 2.5 \
                       walls 200 190 180 top 90 60 50 for home style plain\n\
                       corner -4 -5 0\ncorner 4 -5 0.5\ncorner 4 5.125 0.6\ncorner -4 5.125 0\n\
                       inside 1 0.5 0.4 3 4000000000\nend building\n";

    fn read(text: &str) -> Result<Changes, String> {
        let things = Things::parse(text).map_err(|error| error.reason)?;
        Ok(things.map)
    }

    #[test]
    fn lines_are_read_and_written_again_as_they_were() {
        let text = format!(
            "without building 34.01 -118.49\nwithout bench 34.02 -118.5\n{HUT}\
             tree coast-live-oak 34.01 -118.49 0 base -3 tall 9.5 wide 4\n\
             light 34.01 -118.49 90 base -3 tall 7 charges\n\
             street letter-box 34.01 -118.49 270 base -3 like 77\n"
        );
        let changes = read(&text).unwrap();
        assert_eq!((changes.taken.len(), changes.added.len()), (2, 4));
        let mut back = String::new();
        for taken in &changes.taken {
            let at = (taken.at.latitude_deg, taken.at.longitude_deg);
            write_taken(&mut back, taken.kind, at);
        }
        for added in &changes.added {
            assert_eq!(tidied(added.thing.clone()), added.thing);
            let (north, east) = (added.at.latitude_deg, added.at.longitude_deg);
            let facing = to_parts(added.facing_rad.to_degrees(), 10.0);
            let at = format!("{north} {east} {facing}");
            write_added(&mut back, &added.thing, &at, added.base_m);
        }
        assert_eq!(back, text);
    }

    #[test]
    fn every_species_and_style_has_a_word_that_is_read() {
        for species in TreeSpecies::ALL {
            let mut text = String::new();
            let tree = MapThing::Tree {
                species,
                height_m: 5.0,
                crown_m: 2.0,
            };
            write_added(&mut text, &tree, "34 -118 0", 0.0);
            assert_eq!(read(&text).unwrap().added[0].thing, tree, "{text}");
        }
        for style in Style::ALL {
            let mut text = String::new();
            let MapThing::Building(hut) = &read(HUT).unwrap().added[0].thing else {
                panic!("no building");
            };
            let hut = MapThing::Building(Arc::new(Shell {
                style,
                ..(**hut).clone()
            }));
            write_added(&mut text, &hut, "34 -118 0", 0.0);
            assert_eq!(read(&text).unwrap().added[0].thing, hut, "{text}");
        }
    }

    #[test]
    fn lines_that_say_nonsense_are_refused() {
        for (text, why) in [
            ("without house 34 -118", "no thing of the map"),
            ("without tree 34", "longitude"),
            ("without tree 34 -118 0", "too many"),
            ("tree cactus-king 34 -118 0 base 0 tall 3 wide 1", "no tree"),
            ("street building 34 -118 0 base 0 like 1", "no thing along"),
            ("street bench 34 -118 0 base 0 like 1.5", "whole"),
            ("light 34 -118 0 base nan tall 7", "not nan"),
            ("light 34 -118 0 base 0 tall 7 shines", "charges"),
            ("corner 1 2 3", "not a line"),
        ] {
            let error = read(text).unwrap_err();
            assert!(error.contains(why), "{text}: {error}");
        }
        for (from, to, why) in [
            ("gabled", "deck", "no roof"),
            ("inside 1", "inside 7", "wall that is not"),
            ("end building\n", "", "does not end"),
            ("corner 4 -5 0.5\ncorner 4 5.125 0.6\n", "", "no ground"),
            ("corner 4 -5", "corner 4000 -5", "how far"),
            ("end building", "place a bench 34 -118 0", "ends with"),
        ] {
            let error = read(&HUT.replace(from, to)).unwrap_err();
            assert!(error.contains(why), "{to}: {error}");
        }
        let many = "without tree 34 -118\n".repeat(MOST_TAKEN + 1);
        assert!(read(&many).is_err());
        assert!(read(&HUT.repeat(MOST_ADDED + 1)).is_err());
    }
}
