//! What there is to do, written in the map while one plays, to be clicked on and led to.

use crate::earth::guide::Guide;
use crate::earth::labels::project;
use crate::earth::pins::covers;
use crate::earth::welcome::{Outing, OutingKind};
use ow_geo::Geodetic;
use ow_port_platform::Viewport;
use ow_port_ui::{Anchor, PlacedWidget, Widget};
use ow_world::View;

/// The sizes of a mark and of the words, in logical pixels, and how wide a letter is as a
/// share of that.
const MARK_PX: f32 = 20.0;
const WORDS_PX: f32 = 13.0;
const LETTER_WIDE: f32 = 0.52;
/// The colour of a mark and its words, and that of where the player is led.
const COLOR: [f32; 4] = [1.0, 0.86, 0.45, 1.0];
const LED_COLOR: [f32; 4] = [0.45, 0.9, 1.0, 1.0];
const YOU_COLOR: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
/// Marks nearer to each other than this, in logical pixels, are one.
const MARKS_APART_PX: f32 = 18.0;

/// The mark of a kind of thing to do. They differ in form, and not only in colour.
fn mark(kind: OutingKind) -> &'static str {
    match kind {
        OutingKind::Person => "!",
        OutingKind::Vehicle => "^",
        OutingKind::Shore => "~",
        OutingKind::Sight => "*",
    }
}

fn words_at(text: String, [x, y]: [f32; 2], size_px: f32, color: [f32; 4]) -> PlacedWidget {
    let wide_px = text.chars().count() as f32 * size_px * LETTER_WIDE;
    PlacedWidget {
        anchor: Anchor::TopLeft,
        offset_px: [x - wide_px / 2.0, y - size_px / 2.0],
        widget: Widget::Text {
            text,
            size_px,
            color,
        },
    }
}

/// Where the player is, what there is to do and where the player is led, as the map shows them: a mark for each,
/// and its words over that where there is room. What comes first has the room. `turn` puts a
/// line in the player's language.
pub(super) fn signs(
    you: Option<Geodetic>,
    outings: &[Outing],
    guide: Option<&Guide>,
    view: &View,
    viewport: Viewport,
    turn: &dyn Fn(&mut String),
) -> Vec<PlacedWidget> {
    let on_screen = |at: Geodetic| Some(project(view, viewport, at.to_ecef())?.0);
    let you = you.map(|at| ("+", "You are here", at, YOU_COLOR));
    let led = guide.map(|guide| ("X", guide.name.as_str(), guide.target, LED_COLOR));
    let is_led_to = |outing: &&Outing| guide.is_none_or(|guide| guide.name != outing.words);
    let outings = outings.iter().filter(is_led_to);
    let all = you
        .into_iter()
        .chain(led)
        .chain(outings.map(|outing| (mark(outing.kind), outing.words.as_str(), outing.at, COLOR)));
    let mut marks: Vec<[f32; 2]> = Vec::new();
    let mut named: Vec<(String, [f32; 2], [f32; 4])> = Vec::new();
    let mut widgets = Vec::new();
    for (sign, words, at, color) in all {
        let Some([x, y]) = on_screen(at) else {
            continue;
        };
        let is_taken = |other: &[f32; 2]| (other[0] - x).hypot(other[1] - y) < MARKS_APART_PX;
        if marks.iter().any(is_taken) {
            continue;
        }
        marks.push([x, y]);
        widgets.push(words_at(sign.to_owned(), [x, y], MARK_PX, color));
        // A way may lead on without saying where to.
        if words.is_empty() {
            continue;
        }
        let mut words = words.to_owned();
        turn(&mut words);
        named.push((words, [x, y - (MARK_PX + WORDS_PX) / 2.0 - 3.0], color));
    }
    // No words over a mark, and none over others.
    let mut taken: Vec<[f32; 4]> = widgets.iter().filter_map(covers).collect();
    for (words, at, color) in named {
        let placed = words_at(words, at, WORDS_PX, color);
        let Some(place) = covers(&placed) else {
            continue;
        };
        if !taken
            .iter()
            .any(|other| super::friends::overlap(&place, other))
        {
            taken.push(place);
            widgets.push(placed);
        }
    }
    widgets
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::earth::{CameraPose, FlyCamera};

    #[test]
    fn what_is_first_has_the_room_for_its_words_and_every_place_a_mark() {
        let viewport = Viewport {
            width_px: 1_280,
            height_px: 720,
            scale_factor: 1.0,
        };
        let pose = CameraPose::from_degrees(34.01, -118.5, 3_000.0, 0.0, -89.0);
        let view = FlyCamera::new(pose).view(viewport);
        let outing = |words: &str, latitude_deg: f64, kind| Outing {
            kind,
            ..Outing::new(words, Geodetic::from_degrees(latitude_deg, -118.5, 0.0))
        };
        let outings = [
            outing("Ana, who waits", 34.0100, OutingKind::Person),
            outing("Horses", 34.0160, OutingKind::Vehicle),
            outing("Chess", 34.0100, OutingKind::Sight),
            outing("Far away", 36.0, OutingKind::Sight),
        ];
        let guide = Guide {
            name: "Horses".to_owned(),
            target: outings[1].at,
            line: Vec::new(),
            length_m: 0.0,
            seconds: 0.0,
            by: crate::earth::By::Foot,
            ride: None,
        };
        let you = Some(Geodetic::from_degrees(34.0040, -118.5, 0.0));
        let told = |guide: Option<&Guide>| {
            let signs = signs(you, &outings, guide, &view, viewport, &|_| {});
            let text = signs.into_iter().filter_map(|it| match it.widget {
                Widget::Text { text, .. } => Some(text),
                _ => None,
            });
            text.collect::<Vec<_>>()
        };
        assert_eq!(
            told(None),
            ["+", "!", "^", "You are here", "Ana, who waits", "Horses"]
        );
        // Where the player is led has a mark of its own, and the first claim to room.
        assert_eq!(
            told(Some(&guide)),
            ["+", "X", "!", "You are here", "Horses", "Ana, who waits"]
        );
    }
}
