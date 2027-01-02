//! The wheel of what can be held, laid out round the middle of the screen.
//!
//! It is a list like any other to the server and to whoever has it read out; only here it is
//! drawn as a ring, where a direction is enough to choose. Where on the ring a choice is
//! depends on nothing but how many there are, so what reads a mouse, a stick or a finger needs
//! no more than the direction from the middle.

use super::WHEEL_HEADING;
use super::hud::text_width_px;
use crate::settings::Language;
use ow_port_ui::{Anchor, PlacedWidget, Widget};
use std::f32::consts::TAU;
use std::sync::{Arc, OnceLock};

/// How far from the middle the names are, in logical pixels, in a window with room and on a
/// phone.
const RADIUS_PX: (f32, f32) = (150.0, 108.0);
/// How far inside and outside the names the ring reaches, as shares of that.
const INNER: f32 = 0.5;
const OUTER: f32 = 1.42;
/// A lower window than this has the ring of a phone, in logical pixels.
const LOW_PX: f32 = 520.0;
/// The size of the names, in logical pixels, and the longest name, in letters.
const NAME_PX: f32 = 16.0;
const LONGEST_NAME: usize = 20;
/// The ring and the part of it that is chosen: red, green, blue and alpha in sRGB.
const RING: [u8; 4] = [12, 16, 22, 165];
const CHOSEN: [u8; 4] = [196, 138, 24, 225];
const WORDS: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
/// What its picture is known by, clear of those of other things.
const REVISION: u64 = 5 << 40;
const QUIET: [f32; 4] = [0.75, 0.78, 0.82, 1.0];

/// Whether an open list is the wheel, in whatever language it is told.
pub(crate) fn is_wheel(lines: &[String]) -> bool {
    static HEADINGS: OnceLock<[Option<&str>; Language::ALL.len()]> = OnceLock::new();
    lines.first().is_some_and(|heading| {
        let headings =
            HEADINGS.get_or_init(|| Language::ALL.map(|it| it.whole_phrase(WHEEL_HEADING)));
        heading == WHEEL_HEADING || headings.contains(&Some(heading.as_str()))
    })
}

/// The lines of a wheel that stand on its ring, by their places among all: all that have a
/// number but the one that closes it.
pub(crate) fn on_ring(lines: &[String]) -> Vec<usize> {
    let numbered = lines.iter().enumerate().skip(1).filter(|(_, line)| {
        let words = line.trim_start_matches("> ");
        words.starts_with(|it: char| ('1'..='9').contains(&it))
    });
    numbered.map(|(at, _)| at).collect()
}

/// Which of `count` choices lies in a direction from the middle, right and down, the first
/// straight up and the others with the clock. `None` without a direction or a choice.
pub(crate) fn toward((right, down): (f32, f32), count: usize) -> Option<usize> {
    if count == 0 || (right == 0.0 && down == 0.0) {
        return None;
    }
    let turned = right.atan2(-down).rem_euclid(TAU) / TAU;
    Some((turned * count as f32).round() as usize % count)
}

fn way_of(at: usize, count: usize) -> (f32, f32) {
    let (sin, cos) = (at as f32 / count.max(1) as f32 * TAU).sin_cos();
    (sin, -cos)
}

/// How far from the middle of a window so high the names are, in logical pixels. `scale` is how
/// much larger than usual text is drawn.
fn radius_px(high_px: f32, scale: f32) -> f32 {
    let wanted_px = if high_px < LOW_PX {
        RADIUS_PX.1
    } else {
        RADIUS_PX.0
    };
    // The picture of it has a largest side.
    let most_px = Widget::MAX_IMAGE_SIDE_PX as f32 * 0.5 / OUTER;
    (wanted_px * scale).min(high_px * 0.5 / OUTER).min(most_px)
}

/// How far from the middle a tap is for a choice on the ring: from there and to there, in
/// logical pixels. Nearer it closes the wheel.
pub(crate) fn reach_px(high_px: f32, scale: f32) -> (f32, f32) {
    let radius_px = radius_px(high_px, scale);
    (radius_px * INNER, radius_px * OUTER)
}

/// The picture of the ring, drawn anew when something else is chosen.
#[derive(Debug, Default)]
pub(crate) struct Ring {
    /// How wide it is in pixels, how many choices it has and which is marked.
    drawn: (u32, usize, Option<usize>),
    revision: u64,
    rgba: Option<Arc<[u8]>>,
}

impl Ring {
    /// What to draw for a wheel in a window `high_px` logical pixels high, with the text
    /// `scale` times as large as usual.
    pub(crate) fn widgets(
        &mut self,
        lines: &[String],
        high_px: f32,
        scale: f32,
    ) -> Vec<PlacedWidget> {
        let places = on_ring(lines);
        let marked = places.iter().position(|at| {
            let line = lines.get(*at);
            line.is_some_and(|line| line.starts_with("> "))
        });
        let radius_px = radius_px(high_px, scale);
        let side_px = ((radius_px * OUTER * 2.0) as u32).clamp(16, Widget::MAX_IMAGE_SIDE_PX);
        let wanted = (side_px, places.len(), marked);
        let rgba = match &self.rgba {
            Some(rgba) if self.drawn == wanted => rgba.clone(),
            _ => {
                self.drawn = wanted;
                self.revision += 1;
                self.rgba.insert(picture(wanted)).clone()
            }
        };
        let half_px = side_px as f32 * 0.5;
        let mut widgets = vec![PlacedWidget {
            anchor: Anchor::Center,
            offset_px: [-half_px, -half_px],
            widget: Widget::Image {
                width_px: side_px,
                height_px: side_px,
                revision: REVISION + self.revision,
                rgba,
            },
        }];
        let mut write = |words: &str, (x, y): (f32, f32), size_px: f32, color| {
            widgets.push(PlacedWidget {
                anchor: Anchor::Center,
                offset_px: [x - text_width_px(words, size_px) * 0.5, y - size_px * 0.6],
                widget: Widget::Text {
                    text: words.to_owned(),
                    size_px,
                    color,
                },
            });
        };
        let name_px = NAME_PX * scale.clamp(0.8, 1.5);
        for (place, at) in places.iter().enumerate() {
            let Some(line) = lines.get(*at) else {
                continue;
            };
            let (right, down) = way_of(place, places.len());
            let words = line.trim_start_matches("> ");
            let mut letters = words.chars();
            let short: String = letters.by_ref().take(LONGEST_NAME + 2).collect();
            let words = if letters.next().is_some() {
                short.trim_end()
            } else {
                words
            };
            write(words, (right * radius_px, down * radius_px), name_px, WORDS);
        }
        // What is said in the middle, or how to put it away.
        let said = lines.get(1).filter(|said| !said.is_empty());
        let middle = said.or(lines.last().filter(|_| lines.len() > 2));
        if let Some(words) = middle {
            write(words, (0.0, 0.0), name_px * 0.9, QUIET);
        }
        widgets
    }
}

/// The ring as it is drawn: a band with the part of it in another colour that is marked.
fn picture((side_px, count, marked): (u32, usize, Option<usize>)) -> Arc<[u8]> {
    let half = side_px as f32 * 0.5;
    let mut rgba = Vec::with_capacity((side_px * side_px * 4) as usize);
    for y in 0..side_px {
        for x in 0..side_px {
            let (right, down) = (x as f32 + 0.5 - half, y as f32 + 0.5 - half);
            let far = right.hypot(down);
            // A pixel's width of softness at both rims.
            let edge = (half - far).min(far - half * INNER / OUTER).clamp(0.0, 1.0);
            let is_marked = marked.is_some() && toward((right, down), count) == marked;
            let [red, green, blue, alpha] = if is_marked { CHOSEN } else { RING };
            rgba.extend([red, green, blue, (f32::from(alpha) * edge) as u8]);
        }
    }
    rgba.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(names: &[&str]) -> Vec<String> {
        let mut lines = vec![WHEEL_HEADING.to_owned(), String::new()];
        lines.extend(names.iter().map(|name| (*name).to_owned()));
        lines
    }

    #[test]
    fn a_direction_chooses_what_is_drawn_there() {
        for count in 1..10 {
            for at in 0..count {
                let (right, down) = way_of(at, count);
                assert_eq!(toward((right * 3.0, down * 3.0), count), Some(at));
            }
        }
        assert_eq!(toward((0.0, 0.0), 4), None);
        assert_eq!(toward((0.0, -5.0), 0), None);
        // Straight up is the first and to the right the second of four.
        assert_eq!(toward((0.2, -5.0), 4), Some(0));
        assert_eq!(toward((5.0, 0.2), 4), Some(1));
    }

    #[test]
    fn the_wheel_is_known_in_every_language() {
        for language in Language::ALL {
            assert!(is_wheel(&[language.line(WHEEL_HEADING)]), "{language:?}");
        }
        assert!(!is_wheel(&lines(&["1 Bat"])[1..]));
    }

    #[test]
    fn the_ring_fits_its_window_and_marks_what_is_chosen() {
        let wheel = lines(&["1 Bat (in hand)", "> 2 Rope", "9 Empty hands", "0 Close"]);
        assert!(is_wheel(&wheel));
        assert_eq!(on_ring(&wheel), [2, 3, 4]);
        let mut ring = Ring::default();
        for (high_px, scale) in [(360.0, 1.0), (720.0, 1.0), (1080.0, 2.0)] {
            let widgets = ring.widgets(&wheel, high_px, scale);
            assert_eq!(
                widgets.len(),
                1 + 3 + 1,
                "the ring, three names and the middle"
            );
            let Widget::Image { width_px, rgba, .. } = &widgets[0].widget else {
                panic!("the ring comes first");
            };
            assert!(*width_px as f32 <= high_px && *width_px <= Widget::MAX_IMAGE_SIDE_PX);
            let in_color = rgba.chunks(4).filter(|pixel| pixel[..3] == CHOSEN[..3]);
            let share = in_color.count() as f32 / (width_px * width_px) as f32;
            assert!((0.25..0.4).contains(&share), "{share}");
        }
    }
}
