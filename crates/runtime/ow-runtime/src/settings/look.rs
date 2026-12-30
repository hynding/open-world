//! The pages of the menu on which a player chooses how they look.

use ow_session::{Feature, Guise};

/// What there is to choose on each page, with what it is called. How tall somebody is is not
/// among it: what a player steps on and holds on to is measured for one height.
pub(super) const PAGES: [&[(Feature, &str)]; 3] = [
    &[
        (Feature::Skin, "Skin"),
        (Feature::Face, "Face"),
        (Feature::Eyes, "Eyes"),
        (Feature::Hair, "Hair"),
        (Feature::HairColor, "Hair colour"),
        (Feature::Beard, "Beard"),
        (Feature::Glasses, "Glasses"),
        (Feature::Hat, "Hat"),
    ],
    &[
        (Feature::Top, "Top"),
        (Feature::TopColor, "Top colour"),
        (Feature::Print, "On it"),
        (Feature::Bottom, "Below"),
        (Feature::BottomColor, "Its colour"),
        (Feature::Shoes, "Shoes"),
        (Feature::Bag, "Bag"),
    ],
    &[
        (Feature::Frame, "Build"),
        (Feature::Girth, "Weight"),
        (Feature::Age, "Age"),
    ],
];

/// The lines of a page, for somebody who looks so. The last ones lead on.
pub(super) fn lines(page: usize, look: &Guise) -> Vec<String> {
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
    if page + 1 == PAGES.len() {
        lines.push("Look like somebody else".to_owned());
    }
    lines.push(
        ["Clothes", "Body", "Face and hair"]
            .get(page)
            .copied()
            .unwrap_or_default()
            .to_owned(),
    );
    lines
}

/// What choosing a line of a page does, by its number from 1: another look, or another page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Chosen {
    Look(Guise),
    Page(usize),
    Nothing,
}

/// Chooses a line of a page.
pub(super) fn choose(page: usize, number: usize, look: &Guise) -> Chosen {
    let rows = PAGES.get(page).copied().unwrap_or_default();
    if let Some((feature, _)) = number.checked_sub(1).and_then(|row| rows.get(row)) {
        let next = (look.kind(*feature) + 1) % feature.kinds().max(1);
        return Chosen::Look(look.with(*feature, next));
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

    #[test]
    fn every_kind_of_everything_can_be_chosen_and_is_named() {
        let mut look = Guise::invented(5).of_usual_height();
        for (page, rows) in PAGES.iter().enumerate() {
            // What a phone's screen and the digits have room for.
            assert!(lines(page, &look).len() <= 9);
            for (row, (feature, words)) in rows.iter().enumerate() {
                let was = look;
                let mut seen = Vec::new();
                for _ in 0..feature.kinds() {
                    let line = lines(page, &look).swap_remove(row);
                    assert!(line.starts_with(words), "{line}");
                    seen.push(line);
                    let Chosen::Look(next) = choose(page, row + 1, &look) else {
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
        assert_eq!(choose(0, 9, &look), Chosen::Page(1));
        assert_eq!(choose(1, 8, &look), Chosen::Page(2));
        assert_eq!(choose(2, 5, &look), Chosen::Page(0));
        assert_eq!(choose(1, 9, &look), Chosen::Nothing);
        let Chosen::Look(other) = choose(2, 4, &look) else {
            panic!("nobody else");
        };
        assert_ne!(
            other.with(Feature::Height, 0),
            look.with(Feature::Height, 0)
        );
    }
}
