//! Makes a mod out of a model or a map that was made for another program.
//!
//! An adapter of the import port has read the file. What came of it is cut into parts
//! that the models of a mod can hold, what is solid of each is worked out, and the text
//! of the mod is written round them, with each part at its place on the Earth. What comes
//! out is an ordinary mod: whoever plays with it needs nothing of what read the file.

mod gather;
mod solids;

pub use solids::{SolidBox, solids_of};

use gather::{Most, Part, model_of, parts_of, things_of};
use ow_geo::{Geodetic, LocalFrame};
use ow_math::{DVec3, Quat, Transform, Vec3};
use ow_mods::{
    Files, MOST_FILE_BYTES, MOST_MOD_FILE_BYTES, MOST_PIECES, MOST_STANDING, MOST_THINGS_BYTES, Mod,
};
use ow_port_import::{Imported, Origin};
use ow_port_models::ModelData;
use std::fmt::Write as _;

/// The most parts that a mod is made in, each a file and a model of its own.
const MOST_PARTS: usize = 30;
/// How many bytes a line for a solid takes at most, and how many are left for the rest of the
/// text.
const SOLID_BYTES: usize = 72;
const REST_BYTES: usize = 12 * 1024;
/// How much one file of a mod may hold for a client to show it.
const MOST_CORNERS: usize = 100_000;
const MOST_OF_A_FILE: Most = Most {
    materials: 32,
    textures: 8,
};
/// How long, wide or high one solid of a mod may be, and how far from the origin of its model,
/// in metres.
const LONGEST_SOLID_M: f32 = 100.0;
const REACH_M: f32 = 100.0;
/// The longest names of things and credits that are kept, in characters.
const LONGEST_TITLE: usize = 48;
const LONGEST_ABOUT: usize = 180;

/// How a mod is to be made.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Making {
    /// What the mod is known by: lower-case letters, digits and hyphens.
    pub name: String,
    /// What players see. Empty for one made from the name.
    pub title: String,
    /// Where its middle is put, instead of where the file says.
    pub at: Option<Origin>,
    /// How many degrees clockwise from north its front is turned, with `at`.
    pub facing_deg: f64,
    /// How many times its size it is made.
    pub scale: f64,
    /// What it is made of, as in the text of a mod, for it to break. Empty for what nothing
    /// breaks.
    pub made_of: String,
}

/// A mod that was made.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Made {
    /// The text of it.
    pub text: String,
    /// The files that lie beside it.
    pub files: Files,
    /// What there is to say of it, for whoever asked.
    pub notes: Vec<String>,
}

/// Writes a model as a file that the game reads, or says why not.
pub type WriteModel<'a> = dyn Fn(&ModelData) -> Result<Vec<u8>, String> + 'a;

/// The words of some text that can be shown on a line, up to so many characters.
fn on_a_line(text: &str, most: usize) -> String {
    let plain = |letter: char| {
        if letter.is_control() || matches!(letter, '\u{ad}' | '\u{200b}'..='\u{206f}' | '\u{feff}')
        {
            ' '
        } else {
            letter
        }
    };
    let text: String = text.chars().map(plain).collect();
    let words: Vec<&str> = text.split_whitespace().collect();
    words.join(" ").chars().take(most).collect()
}

/// Turns and sizes what was taken in about the middle of its foot, which becomes its origin.
fn put_about_its_foot(model: &mut ModelData, making: &Making) {
    let things = things_of(model);
    let corners = things.iter().flat_map(|thing| &thing.triangles);
    let corners = corners.flat_map(|(_, corners)| corners.iter().map(|corner| corner.at));
    let Some((low, high)) =
        (corners.map(|at| (at, at))).reduce(|(low, high), (at, _)| (low.min(at), high.max(at)))
    else {
        return;
    };
    let scale = making.scale;
    let foot = DVec3::new((low.x + high.x) * 0.5, low.y, (low.z + high.z) * 0.5);
    let turned = Quat::from_rotation_y(-(making.facing_deg.to_radians() as f32));
    for node in model.nodes.iter_mut().filter(|node| node.parent.is_none()) {
        let was = node.local_transform;
        node.local_transform = Transform {
            translation: turned.as_dquat().rotate((was.translation - foot) * scale),
            rotation: (turned * was.rotation).normalize(),
            scale: was.scale * scale as f32,
        };
    }
}

/// Makes a mod of what was taken in. `write` makes the files of it.
pub fn make_mod(
    imported: Imported,
    making: &Making,
    write: &WriteModel<'_>,
) -> Result<Made, String> {
    let Imported {
        mut model,
        origin,
        credits,
        mut notes,
    } = imported;
    if !(0.000_1..=10_000.0).contains(&making.scale) {
        return Err(format!("it cannot be made {} times its size", making.scale));
    }
    let origin = match (making.at, origin) {
        (Some(at), _) => {
            put_about_its_foot(&mut model, making);
            at
        }
        (None, Some(origin)) => origin,
        (None, None) => {
            let mut why = "nobody knows where on the Earth it is: say where to put it".to_owned();
            if !notes.is_empty() {
                let _ = write!(why, " ({})", notes.join("; "));
            }
            return Err(why);
        }
    };
    let things = things_of(&model);
    if things.is_empty() {
        return Err("there is nothing in it to be seen".to_owned());
    }
    let how_many = things.len();
    let parts = parts_of(things, MOST_PARTS).ok_or_else(|| {
        format!(
            "it is too large for one mod, which has room for about {MOST_PARTS} parts of 120 m: \
             take a smaller part of it"
        )
    })?;
    notes.push(format!("{how_many} things in {} models", parts.len()));

    let budget = (MOST_THINGS_BYTES - REST_BYTES) / SOLID_BYTES;
    let each = (budget.min(MOST_STANDING) / parts.len().max(1)).clamp(1, MOST_PIECES);
    let frame = LocalFrame::at(Geodetic::from_degrees(
        origin.latitude_deg,
        origin.longitude_deg,
        0.0,
    ));
    let title = if making.title.is_empty() {
        making.name.replace('-', " ")
    } else {
        making.title.clone()
    };
    let mut text = format!(
        "# Made from a file of another program. See docs/modding.md for what each line means.\n\
         mod {}\ntitle {}\n",
        making.name,
        on_a_line(&title, LONGEST_TITLE)
    );
    if let Some(by) = credits.first().map(|by| on_a_line(by, LONGEST_TITLE)) {
        let _ = writeln!(text, "by {by}");
    }
    let credits = on_a_line(&credits.join("; "), LONGEST_ABOUT);
    if !credits.is_empty() {
        let _ = writeln!(text, "about From {credits}");
    }
    text.push_str("version 1.0\nfor 1\n\n");

    let mut made = Made::default();
    let (mut models, mut places) = (String::new(), String::new());
    let (mut bytes, mut bare, mut solids, mut beyond) = (0, 0, 0, 0);
    for (number, part) in parts.iter().enumerate() {
        let name = format!("part-{}", number + 1);
        let (model, without) = model_of(part, &model, &MOST_OF_A_FILE);
        bare += without;
        let corners: usize = (model.nodes.iter().flat_map(|node| &node.primitives))
            .map(|primitive| primitive.mesh.positions.len())
            .sum();
        if corners > MOST_CORNERS {
            return Err(format!(
                "{}: {corners} corners in one place are too many, for a model has at most \
                 {MOST_CORNERS}: take a simpler or a smaller one",
                called(part)
            ));
        }
        let file = write(&model)?;
        if file.len() > MOST_FILE_BYTES {
            return Err(format!(
                "{}: it takes {} KiB, and a file of a mod at most {}: take smaller pictures or a \
                 smaller part",
                called(part),
                file.len() / 1024,
                MOST_FILE_BYTES / 1024
            ));
        }
        bytes += file.len();
        if bytes > MOST_MOD_FILE_BYTES {
            return Err(format!(
                "it takes more than the {} KiB that the files of one mod may: take a smaller part \
                 of it",
                MOST_MOD_FILE_BYTES / 1024
            ));
        }
        let _ = writeln!(text, "file {name}.glb");
        made.files.insert(format!("{name}.glb"), file.into());

        if !part.name.is_empty() {
            let _ = writeln!(models, "# {}", on_a_line(&part.name, LONGEST_TITLE));
        }
        let _ = writeln!(models, "model {name}");
        if !making.made_of.is_empty() {
            let _ = writeln!(models, "made-of {}", making.made_of);
        }
        let _ = writeln!(models, "mesh {name}.glb 0 0 0 1");
        let triangles: Vec<[Vec3; 3]> = (part.triangles.iter())
            .map(|(_, corners)| {
                corners
                    .each_ref()
                    .map(|corner| (corner.at - part.foot).as_vec3())
            })
            .collect();
        let whole = solids_of(&triangles, each);
        for solid in whole.iter().flat_map(|solid| solid.cut(LONGEST_SOLID_M)) {
            if solid.middle.abs().to_array().iter().any(|it| *it > REACH_M) {
                beyond += 1;
                continue;
            }
            solids += 1;
            let _ = writeln!(models, "{}", line_of(&solid));
        }
        models.push_str("end model\n\n");

        let at = Geodetic::from_ecef(frame.to_world(DVec3::new(part.foot.x, 0.0, part.foot.z)));
        let _ = writeln!(
            places,
            "place {name} {name} {:.7} {:.7} 0",
            at.latitude_deg(),
            at.longitude_deg()
        );
    }
    if bare > 0 {
        made.notes.push(format!(
            "{bare} materials go without some of their pictures: a file has at most {}",
            MOST_OF_A_FILE.textures
        ));
    }
    if beyond > 0 {
        made.notes.push(format!(
            "what is higher than {REACH_M} m is seen and not solid"
        ));
    }
    notes.push(format!(
        "{solids} solids, {} KiB of models",
        bytes.div_ceil(1024)
    ));
    let text = format!("{text}\n{models}{places}");
    // What it gives is read the way the game will.
    let mut read = Mod::parse(&text).map_err(|error| format!("what was made is wrong: {error}"))?;
    read.bring(made.files.clone())
        .map_err(|error| format!("what was made is wrong: {error}"))?;
    made.text = text;
    notes.append(&mut made.notes);
    made.notes = notes;
    Ok(made)
}

fn called(part: &Part) -> &str {
    if part.name.is_empty() {
        "a part of it"
    } else {
        &part.name
    }
}

/// The line of a mod for a solid.
fn line_of(solid: &SolidBox) -> String {
    let (at, size) = (solid.middle, solid.size);
    let mut line = format!(
        "solid box {:.2} {:.2} {:.2} {:.2} {:.2} {:.2}",
        at.x, at.y, at.z, size.x, size.y, size.z
    );
    let turned = solid.turned_rad.to_degrees();
    if turned.abs() > 0.05 {
        let _ = write!(line, " turn {turned:.1}");
    }
    line
}

#[cfg(test)]
mod tests;
