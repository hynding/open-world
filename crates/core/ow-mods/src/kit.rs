//! The kit: models of the game's own that any mod may put down by name.
//!
//! They are written as the models of a mod are, in `kit.things`. A `place` line that names a
//! model the mod has not is given the one of the kit that is called so.

use crate::things::{Model, ThingsReader};
use std::collections::BTreeMap;
use std::sync::OnceLock;

const TEXT: &str = include_str!("kit.things");
/// What a line of the text that begins a group starts with.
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

/// The models of the kit, by group, in the order they are offered.
pub fn kit() -> &'static [KitGroup] {
    static GROUPS: OnceLock<Vec<KitGroup>> = OnceLock::new();
    GROUPS.get_or_init(|| {
        let mut groups: Vec<KitGroup> = Vec::new();
        let mut about = "";
        for line in TEXT.lines() {
            if let Some(title) = line.strip_prefix(GROUP) {
                groups.push(KitGroup {
                    title,
                    models: Vec::new(),
                });
            } else if let Some(words) = line.strip_prefix("# ") {
                about = words;
            } else if let (Some(word), Some(group)) =
                (line.strip_prefix("model "), groups.last_mut())
            {
                group.models.push(KitModel { word, about });
            }
        }
        groups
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
        for group in kit() {
            assert!((1..=9).contains(&group.models.len()), "{}", group.title);
            for model in &group.models {
                assert!(seen.insert(model.word), "{} is there twice", model.word);
                assert!(!model.about.is_empty() && model.about.is_ascii());
                let it = kit_model(model.word).unwrap();
                assert!(it.made_of.is_some(), "{} never breaks", model.word);
                let lowest = it
                    .pieces
                    .iter()
                    .map(|piece| piece.center.y - piece.size.y * 0.5)
                    .fold(f32::INFINITY, f32::min);
                assert!(lowest < 0.3, "{} is off the ground: {lowest}", model.word);
            }
        }
        assert!((1..=8).contains(&kit().len()));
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
