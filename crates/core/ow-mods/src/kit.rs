//! The kit: models of the game's own that any mod may put down by name.
//!
//! They are written as the models of a mod are, in `kit.things`. A `place` line that names a
//! model the mod has not is given the one of the kit that is called so.

use crate::things::{Model, ThingsReader};
use std::collections::BTreeMap;
use std::sync::OnceLock;

const TEXT: &str = include_str!("kit.things");
/// What a line of the text that begins a theme starts with, and one that begins a group in it.
const THEME: &str = "# === ";
const GROUP: &str = "# == ";

/// A model of the kit, as somebody who looks for one is shown it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KitModel {
    /// What a `place` line calls it.
    pub word: &'static str,
    /// What it is, in a few words.
    pub about: &'static str,
}

/// Models of the kit that belong together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KitGroup {
    /// What they are.
    pub title: &'static str,
    /// The models.
    pub models: Vec<KitModel>,
}

/// Groups of the kit that belong together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KitTheme {
    /// What they are.
    pub title: &'static str,
    /// The groups.
    pub groups: Vec<KitGroup>,
}

impl KitTheme {
    /// Its models, group after group.
    pub fn models(&self) -> impl Iterator<Item = &KitModel> {
        self.groups.iter().flat_map(|group| &group.models)
    }
}

/// The models of the kit, by theme and by group, in the order they are offered.
pub fn kit() -> &'static [KitTheme] {
    static THEMES: OnceLock<Vec<KitTheme>> = OnceLock::new();
    THEMES.get_or_init(|| {
        let mut themes: Vec<KitTheme> = Vec::new();
        let mut about = "";
        for line in TEXT.lines() {
            if let Some(title) = line.strip_prefix(THEME) {
                themes.push(KitTheme {
                    title,
                    groups: Vec::new(),
                });
                continue;
            }
            let Some(theme) = themes.last_mut() else {
                continue;
            };
            if let Some(title) = line.strip_prefix(GROUP) {
                theme.groups.push(KitGroup {
                    title,
                    models: Vec::new(),
                });
            } else if let Some(words) = line.strip_prefix("# ") {
                about = words;
            } else if let (Some(word), Some(group)) =
                (line.strip_prefix("model "), theme.groups.last_mut())
            {
                group.models.push(KitModel { word, about });
            }
        }
        themes
    })
}

/// The model of the kit that is called so.
pub fn kit_model(word: &str) -> Option<&'static Model> {
    static MODELS: OnceLock<BTreeMap<String, Model>> = OnceLock::new();
    let models = MODELS.get_or_init(|| {
        let mut reader = ThingsReader::of_the_kit();
        for line in TEXT.lines().map(str::trim) {
            if !line.is_empty() && !line.starts_with('#') {
                // A test reads every line, so none is lost here.
                let _ = reader.takes(line);
            }
        }
        reader.into_models()
    });
    models.get(word)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Things;
    use ow_assembly::PieceShape;
    use ow_props::Prop;
    use std::collections::BTreeSet;

    #[test]
    fn every_model_of_the_kit_reads_and_stands_on_the_ground() {
        let mut reader = ThingsReader::of_the_kit();
        for (number, line) in TEXT.lines().enumerate() {
            if !line.is_empty() && !line.starts_with('#') {
                assert_eq!(reader.takes(line), Ok(true), "line {}", number + 1);
            }
        }
        let mut seen = BTreeSet::new();
        for theme in kit() {
            assert!((2..=9).contains(&theme.groups.len()), "{}", theme.title);
            for group in &theme.groups {
                assert!((1..=9).contains(&group.models.len()), "{}", group.title);
            }
            for model in theme.models() {
                assert!(seen.insert(model.word), "{} is there twice", model.word);
                assert!(!model.about.is_empty() && model.about.is_ascii());
                let it = kit_model(model.word).unwrap();
                assert!(it.made_of.is_some(), "{} never breaks", model.word);
                let (low, high) = it.bounds_m();
                // What hangs on a wall is thin, and at the height of eyes.
                let hangs = high.z - low.z < 0.3 && (1.0..2.4).contains(&high.y);
                assert!(
                    low.y < 0.3 || hangs,
                    "{} is off the ground: {low:?} to {high:?}",
                    model.word
                );
            }
        }
    }

    #[test]
    fn the_library_can_be_put_down_from_its_first_shelf_to_its_last() {
        let has = |prop: &Prop| {
            let mut models = kit().iter().flat_map(KitTheme::models);
            models.any(|model| {
                let pieces = &kit_model(model.word).unwrap().pieces;
                pieces[0].shape == PieceShape::Prop(*prop)
            })
        };
        let from = usize::from(Prop::CerealBox.number());
        let missing: Vec<&str> = (Prop::ALL.iter().skip(from))
            // A hole is in something else, and nothing to put down.
            .filter(|prop| **prop != Prop::ShotHole && !has(prop))
            .map(|prop| prop.word())
            .collect();
        assert!(missing.is_empty(), "{missing:?}");
    }

    #[test]
    fn a_lamp_of_the_kit_is_lit() {
        for model in kit().iter().flat_map(KitTheme::models) {
            for piece in &kit_model(model.word).unwrap().pieces {
                if let PieceShape::Prop(prop) = piece.shape {
                    assert_eq!(piece.light.is_some(), prop.has_lamp(), "{}", model.word);
                }
            }
        }
    }

    #[test]
    fn a_detailed_model_counts_for_more_than_a_plain_one() {
        assert_eq!(kit_model("block").unwrap().weight(), 1);
        for model in kit().iter().flat_map(KitTheme::models) {
            let weight = kit_model(model.word).unwrap().weight();
            assert!((1..=60).contains(&weight), "{}: {weight}", model.word);
        }
        let piano = kit_model("piano").unwrap().weight();
        let things = Things::parse("place one piano 34 -118 0\nplace two piano 34 -118 9").unwrap();
        assert!(piano > 1);
        assert_eq!(things.standing(), piano * 2);
    }

    #[test]
    fn a_place_may_have_a_model_of_the_kit_and_a_mods_own_goes_first() {
        let things = Things::parse("place one bench 34 -118 0").unwrap();
        assert_eq!(things.models["bench"], *kit_model("bench").unwrap());
        let own = "model bench\npiece box 0 1 0 1 1 1 0 0 0\nend model\n";
        let things = Things::parse(&format!("{own}place one bench 34 -118 0")).unwrap();
        assert_eq!(things.models["bench"].pieces.len(), 1);
    }
}
