//! The pages of the menu on which a player chooses how they look.

use ow_session::{Feature, Guise};

/// What there is to choose on each page, with what it is called. How tall somebody is is not
/// among it: what a player steps on and holds on to is measured for one height.
pub(super) const PAGES: [&[(Feature, &str)]; 4] = [
    &[
        (Feature::Skin, "Skin"),
        (Feature::Face, "Face"),
        (Feature::Eyes, "Eyes"),
        (Feature::Hair, "Hair"),
        (Feature::HairColor, "Hair colour"),
        (Feature::Beard, "Beard"),
    ],
    &[
        (Feature::Top, "Top"),
        (Feature::TopColor, "Top colour"),
        (Feature::Print, "On it"),
        (Feature::Bottom, "Below"),
        (Feature::BottomColor, "Its colour"),
        (Feature::Footwear, "Shoes"),
        (Feature::Shoes, "Shoe colour"),
    ],
    &[
        (Feature::Hat, "Hat"),
        (Feature::Glasses, "Glasses"),
        (Feature::Neckwear, "Round the neck"),
        (Feature::Wristwear, "On the wrist"),
        (Feature::Bag, "Bag"),
    ],
    &[
        (Feature::Frame, "Build"),
        (Feature::Girth, "Weight"),
        (Feature::Age, "Age"),
    ],
];

/// The page on which a character of a mod is chosen, where there are any.
const CHARACTER_PAGE: usize = 3;

/// The characters there are to look like, each with what it is known by and what is read, and
/// the one that is chosen.
#[derive(Debug, Clone, Copy)]
pub(super) struct Characters<'a> {
    pub(super) here: &'a [(String, String)],
    pub(super) chosen: Option<&'a String>,
}

impl Characters<'_> {
    fn place(&self) -> Option<usize> {
        let chosen = self.chosen?;
        self.here.iter().position(|(key, _)| key == chosen)
    }

    /// Whether they are on a page.
    fn are_on(&self, page: usize) -> bool {
        page == CHARACTER_PAGE && !self.here.is_empty()
    }
}

/// The lines of a page, for somebody who looks so. The last ones lead on.
pub(super) fn lines(page: usize, look: &Guise, characters: Characters<'_>) -> Vec<String> {
    let rows = PAGES.get(page).copied().unwrap_or_default();
    let mut lines: Vec<String> = rows
        .iter()
        .map(|(feature, words)| {
            let kind = look.kind(*feature);
            match feature.word(kind) {
                Some(word) => format!("{words}: {word}"),
                None => format!("{words}: {}/{}", kind + 1, feature.kinds()),
            }
        })
        .collect();
    if characters.are_on(page) {
        let chosen = characters.place().and_then(|at| characters.here.get(at));
        let shown = chosen.map_or("none", |(_, shown)| shown);
        lines.push(format!("Character: {shown}"));
    }
    if page + 1 == PAGES.len() {
        lines.push("Look like somebody else".to_owned());
    }
    lines.push(
        ["Clothes", "Hats, bags and more", "Body", "Face and hair"]
            .get(page)
            .copied()
            .unwrap_or_default()
            .to_owned(),
    );
    lines
}

/// What choosing a line of a page does, by its number from 1: another look, or another page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Chosen {
    Look(Guise),
    /// To look like a character, or like none.
    Character(Option<String>),
    Page(usize),
    Nothing,
}

/// Chooses a line of a page.
pub(super) fn choose(
    page: usize,
    number: usize,
    look: &Guise,
    characters: Characters<'_>,
) -> Chosen {
    let rows = PAGES.get(page).copied().unwrap_or_default();
    if let Some((feature, _)) = number.checked_sub(1).and_then(|row| rows.get(row)) {
        let next = (look.kind(*feature) + 1) % feature.kinds().max(1);
        return Chosen::Look(look.with(*feature, next));
    }
    let mut number = number;
    if characters.are_on(page) {
        if number == rows.len() + 1 {
            // After the last one comes none.
            let next = characters.place().map_or(0, |at| at + 1);
            let next = characters.here.get(next).map(|(key, _)| key.clone());
            return Chosen::Character(next);
        }
        number -= 1;
    }
    let is_last = page + 1 == PAGES.len();
    match number - rows.len().min(number) {
        1 if is_last => Chosen::Look(Guise::invented(look.number()).of_usual_height()),
        1 => Chosen::Page(page + 1),
        2 if is_last => Chosen::Page(0),
        _ => Chosen::Nothing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Characters<'_> = Characters {
        here: &[],
        chosen: None,
    };

    #[test]
    fn every_kind_of_everything_can_be_chosen_and_is_named() {
        let mut look = Guise::invented(5).of_usual_height();
        for (page, rows) in PAGES.iter().enumerate() {
            // What a phone's screen and the digits have room for.
            assert!(lines(page, &look, NONE).len() <= 9);
            for (row, (feature, words)) in rows.iter().enumerate() {
                let was = look;
                let mut seen = Vec::new();
                for _ in 0..feature.kinds() {
                    let line = lines(page, &look, NONE).swap_remove(row);
                    assert!(line.starts_with(words), "{line}");
                    seen.push(line);
                    let Chosen::Look(next) = choose(page, row + 1, &look, NONE) else {
                        panic!("{words} chooses nothing");
                    };
                    look = next;
                }
                assert_eq!(look, was, "{words} goes round");
                seen.sort();
                seen.dedup();
                assert_eq!(seen.len(), usize::from(feature.kinds()), "{words}");
            }
        }
        let rows: usize = PAGES.iter().map(|page| page.len()).sum();
        assert_eq!(rows, Feature::ALL.len() - 1, "all but the height");
    }

    #[test]
    fn the_pages_lead_on_and_somebody_else_is_another() {
        let look = Guise::invented(5);
        assert_eq!(choose(0, 7, &look, NONE), Chosen::Page(1));
        assert_eq!(choose(1, 8, &look, NONE), Chosen::Page(2));
        assert_eq!(choose(2, 6, &look, NONE), Chosen::Page(3));
        assert_eq!(choose(3, 5, &look, NONE), Chosen::Page(0));
        assert_eq!(choose(1, 9, &look, NONE), Chosen::Nothing);
        let Chosen::Look(other) = choose(3, 4, &look, NONE) else {
            panic!("nobody else");
        };
        assert_ne!(
            other.with(Feature::Height, 0),
            look.with(Feature::Height, 0)
        );
    }

    #[test]
    fn a_character_is_chosen_where_there_are_any() {
        let look = Guise::invented(5);
        let here = ["a/cat", "a/dog"].map(|key| (key.to_owned(), format!("{key} shown")));
        let mut chosen = None;
        let mut seen = Vec::new();
        for _ in 0..3 {
            let characters = Characters {
                here: &here,
                chosen: chosen.as_ref(),
            };
            assert!(lines(1, &look, characters).len() == lines(1, &look, NONE).len());
            let lines = lines(3, &look, characters);
            assert_eq!(lines.len(), 6);
            seen.push(lines[3].clone());
            assert_eq!(choose(3, 6, &look, characters), Chosen::Page(0));
            let Chosen::Character(next) = choose(3, 4, &look, characters) else {
                panic!("no character");
            };
            chosen = next;
        }
        let words = ["none", "a/cat shown", "a/dog shown"];
        assert_eq!(seen, words.map(|word| format!("Character: {word}")));
        assert_eq!(chosen, None);
        // One that another world has.
        let other = "b/fox".to_owned();
        let characters = Characters {
            here: &here,
            chosen: Some(&other),
        };
        assert_eq!(lines(3, &look, characters)[3], "Character: none");
    }
}
