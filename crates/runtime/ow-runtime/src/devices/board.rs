//! Letters on the screen, for whoever has no keyboard.
//!
//! They are shown while something is being typed and the player last used a
//! gamepad or a touch screen. What is chosen among them comes out as the key
//! of a keyboard, so that typing goes on as it does for everyone else.

use super::Spelling;
use crate::play::{key_of, text_width_px, typed_with_shift};
use ow_port_platform::{GamepadButton, Key};
use ow_port_ui::{Anchor, PlacedWidget, Widget};
use std::sync::Arc;

/// The keys that type something, a row to a line.
const LETTERS: [&str; 4] = ["1234567890", "qwertyuiop", "asdfghjkl-", "zxcvbnm,./"];
/// The last of the third and of the fourth row in what is said, in a name and in a sentence.
/// What is said may begin with a stroke, which asks something of the server.
const MARKS_SAID: (char, char) = ('?', '/');
const MARKS_OF_NAMES: (char, char) = ('-', '?');
const MARKS_OF_SENTENCES: (char, char) = ('\'', '?');
/// How many letters wide the board is.
const COLUMNS: usize = 10;
/// How many rows it has, with the one of long keys under the letters.
const ROWS: usize = LETTERS.len() + 1;
/// The largest and the smallest that a letter's key is, from side to side, in
/// logical pixels.
const KEY_PX: (f32, f32) = (64.0, 24.0);
/// How tall a key is as a share of the screen's height, at most, and in
/// logical pixels, at most.
const TALL: (f32, f32) = (0.11, 48.0);
/// The gap between two keys, in logical pixels.
const GAP_PX: f32 = 4.0;
/// How far above the bottom of the screen the board is, in logical pixels.
const UP_PX: f32 = 40.0;
/// The size of what is on the keys, in logical pixels.
const LABEL_PX: f32 = 18.0;
/// The row and column the mark begins at.
const HOME: (usize, usize) = (2, 4);
/// How far a stick is held over before the mark moves, of 1.
const STICK_FROM: f32 = 0.5;
/// How long it is held before the mark moves again, and then again after that, in
/// seconds.
const AGAIN_S: (f64, f64) = (0.4, 0.12);
/// The first revision of a key's picture, clear of the small map's and of the
/// round buttons'.
const REVISION: u64 = 1 << 41;

/// What a key of the board types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Stroke {
    pub(super) key: Key,
    /// Whether Shift is held with it.
    pub(super) shifted: bool,
}

impl From<Key> for Stroke {
    fn from(key: Key) -> Self {
        Self {
            key,
            shifted: false,
        }
    }
}

/// What types a character, if anything does.
fn stroke_of(letter: char) -> Option<Stroke> {
    if letter == '?' {
        return Some(Stroke {
            key: Key::Slash,
            shifted: true,
        });
    }
    key_of(letter).map(Stroke::from)
}

/// Whether the board has capitals, for the next letter.
fn has_capitals(spelling: Spelling) -> bool {
    matches!(
        spelling,
        Spelling::Naming | Spelling::Telling | Spelling::Writing
    )
}

/// What the long keys under the letters are, with how many letters wide each
/// is.
fn long_keys(spelling: Spelling) -> Vec<(&'static str, Key, usize)> {
    let (other, done) = match spelling {
        Spelling::Finding => (Some("To say"), "Find"),
        Spelling::Saying => (Some("To find"), "Say"),
        Spelling::Naming | Spelling::Telling | Spelling::Writing => (Some("Aa"), "Done"),
        Spelling::Seeking => (None, "Find"),
        Spelling::Commanding => (Some("Finish"), "Do"),
    };
    let mut keys = vec![
        ("Close", Key::Escape, 2),
        ("Space", Key::Space, 2),
        ("Delete", Key::Backspace, 2),
    ];
    let other_key = if has_capitals(spelling) {
        Key::ShiftLeft
    } else {
        Key::Tab
    };
    keys.extend(other.map(|other| (other, other_key, 2)));
    // The last goes on to the end of the row.
    keys.push((done, Key::Enter, if other.is_some() { 2 } else { 4 }));
    keys
}

/// One key of the board.
#[derive(Debug, Clone, PartialEq)]
struct Cap {
    label: String,
    stroke: Stroke,
    row: usize,
    /// The first column it is in, and how many it takes.
    columns: (usize, usize),
}

/// The keys of the board. `capital` is whether the next letter is one.
fn caps(spelling: Spelling, capital: bool) -> Vec<Cap> {
    let marks = match spelling {
        Spelling::Finding | Spelling::Seeking | Spelling::Commanding => None,
        Spelling::Saying => Some(MARKS_SAID),
        Spelling::Naming => Some(MARKS_OF_NAMES),
        Spelling::Telling | Spelling::Writing => Some(MARKS_OF_SENTENCES),
    };
    let letters = LETTERS.iter().enumerate().flat_map(move |(row, letters)| {
        letters
            .chars()
            .enumerate()
            .filter_map(move |(column, letter)| {
                let letter = match (row, marks) {
                    (2, Some((mark, _))) | (3, Some((_, mark))) if column + 1 == COLUMNS => mark,
                    _ => letter,
                };
                let mut stroke = stroke_of(letter)?;
                stroke.shifted |= capital;
                let label = if capital {
                    typed_with_shift(stroke.key).unwrap_or(letter)
                } else {
                    letter
                };
                Some(Cap {
                    label: label.to_string(),
                    stroke,
                    row,
                    columns: (column, 1),
                })
            })
    });
    let mut from = 0;
    let long = long_keys(spelling).into_iter().map(|(label, key, wide)| {
        let cap = Cap {
            label: label.to_owned(),
            stroke: key.into(),
            row: ROWS - 1,
            columns: (from, wide),
        };
        from += wide;
        cap
    });
    letters.chain(long).collect()
}

/// Where a key is on a screen of a width and a height: its left and top edges,
/// its width and its height, all in logical pixels.
fn place(cap: &Cap, (width, height): (f32, f32)) -> [f32; 4] {
    let pitch = ((width - 2.0 * GAP_PX) / COLUMNS as f32).clamp(KEY_PX.1, KEY_PX.0);
    let tall = (height * TALL.0).min(TALL.1);
    let left = (width - pitch * COLUMNS as f32) * 0.5;
    let top = height - UP_PX - (tall + GAP_PX) * ROWS as f32;
    [
        left + pitch * cap.columns.0 as f32,
        top + (tall + GAP_PX) * cap.row as f32,
        pitch * cap.columns.1 as f32 - GAP_PX,
        tall,
    ]
}

/// The letters on the screen and where the mark among them is.
#[derive(Debug, Default)]
pub(super) struct Board {
    row: usize,
    column: usize,
    /// Whether the next letter is a capital.
    capital: bool,
    /// How long until the mark moves again with the stick held over, in
    /// seconds. `None` while it is at rest.
    again_s: Option<f64>,
    /// The pictures drawn so far: width and height in pixels, whether the mark
    /// is there, and the pixels.
    drawn: Vec<(u32, u32, bool, Arc<[u8]>)>,
}

impl Board {
    /// Puts the mark back in the middle, for the next word.
    pub(super) fn rest(&mut self) {
        (self.row, self.column) = HOME;
        (self.again_s, self.capital) = (None, false);
    }

    /// Types what a key of the board stands for. The one for capitals types nothing by itself.
    fn strike(&mut self, stroke: Stroke) -> Option<Stroke> {
        if stroke.key == Key::ShiftLeft {
            self.capital = !self.capital;
            return None;
        }
        // Whoever takes back a letter or leaves a gap still wants the capital.
        if !matches!(stroke.key, Key::Backspace | Key::Space) {
            self.capital = false;
        }
        Some(stroke)
    }

    fn marked(&self, cap: &Cap) -> bool {
        let (from, wide) = cap.columns;
        cap.row == self.row && (from..from + wide).contains(&self.column)
    }

    fn mark(&mut self, cap: &Cap) {
        (self.row, self.column) = (cap.row, cap.columns.0);
    }

    /// Moves the mark so many keys to the right and down, round the edges.
    fn step(&mut self, right: i32, down: i32, spelling: Spelling) {
        let caps = caps(spelling, self.capital);
        if right != 0 {
            let in_row: Vec<&Cap> = caps.iter().filter(|cap| cap.row == self.row).collect();
            let at = in_row.iter().position(|cap| self.marked(cap)).unwrap_or(0) as i32;
            let next = (at + right).rem_euclid(in_row.len().max(1) as i32) as usize;
            if let Some(cap) = in_row.get(next) {
                self.column = cap.columns.0;
            }
        }
        self.row = (self.row as i32 + down).rem_euclid(ROWS as i32) as usize;
    }

    /// What a gamepad's button types, which may move the mark instead.
    pub(super) fn press(&mut self, button: GamepadButton, spelling: Spelling) -> Option<Stroke> {
        match button {
            GamepadButton::DpadLeft => self.step(-1, 0, spelling),
            GamepadButton::DpadRight => self.step(1, 0, spelling),
            GamepadButton::DpadUp => self.step(0, -1, spelling),
            GamepadButton::DpadDown => self.step(0, 1, spelling),
            GamepadButton::South => {
                let mut caps = caps(spelling, self.capital).into_iter();
                let cap = caps.find(|cap| self.marked(cap))?;
                return self.strike(cap.stroke);
            }
            GamepadButton::West => return Some(Key::Backspace.into()),
            GamepadButton::North => return Some(Key::Space.into()),
            GamepadButton::East => return Some(Key::Escape.into()),
            GamepadButton::Select if has_capitals(spelling) => {
                return self.strike(Key::ShiftLeft.into());
            }
            GamepadButton::Select => return Some(Key::Tab.into()),
            GamepadButton::Start => return Some(Key::Enter.into()),
            _ => {}
        }
        None
    }

    /// Moves the mark with a stick held `x` to the right and `y` up, -1 to 1, for
    /// `seconds`.
    pub(super) fn lean(&mut self, (x, y): (f32, f32), seconds: f64, spelling: Spelling) {
        if x.abs().max(y.abs()) < STICK_FROM {
            self.again_s = None;
            return;
        }
        let wait_s = match self.again_s {
            None => AGAIN_S.0,
            Some(left_s) if left_s > seconds => {
                self.again_s = Some(left_s - seconds);
                return;
            }
            Some(_) => AGAIN_S.1,
        };
        self.again_s = Some(wait_s);
        if x.abs() > y.abs() {
            self.step(if x > 0.0 { 1 } else { -1 }, 0, spelling);
        } else {
            self.step(0, if y > 0.0 { -1 } else { 1 }, spelling);
        }
    }

    /// What the key under a finger types, at a place in logical pixels, where the mark goes.
    pub(super) fn touch(
        &mut self,
        (x, y): (f32, f32),
        screen: (f32, f32),
        spelling: Spelling,
    ) -> Option<Stroke> {
        let half = GAP_PX * 0.5;
        let cap = caps(spelling, self.capital).into_iter().find(|cap| {
            let [left, top, wide, tall] = place(cap, screen);
            (left - half..left + wide + half).contains(&x)
                && (top - half..top + tall + half).contains(&y)
        })?;
        self.mark(&cap);
        self.strike(cap.stroke)
    }

    /// The picture of a key.
    fn picture(&mut self, wide: f32, tall: f32, marked: bool) -> Widget {
        let size = |px: f32| (px.round().max(1.0) as u32).min(Widget::MAX_IMAGE_SIDE_PX);
        let (width_px, height_px) = (size(wide), size(tall));
        let known = self
            .drawn
            .iter()
            .find(|(w, h, was, _)| (*w, *h, *was) == (width_px, height_px, marked))
            .map(|(.., rgba)| Arc::clone(rgba));
        let rgba = known.unwrap_or_else(|| {
            // Dark, or pale under the mark, so that nothing behind is read
            // through it.
            let pixel: [u8; 4] = if marked {
                [225, 225, 225, 235]
            } else {
                [16, 18, 22, 225]
            };
            let rgba: Arc<[u8]> = pixel.repeat(width_px as usize * height_px as usize).into();
            self.drawn
                .push((width_px, height_px, marked, Arc::clone(&rgba)));
            rgba
        });
        Widget::Image {
            width_px,
            height_px,
            revision: REVISION
                + (u64::from(width_px) << 12)
                + (u64::from(height_px) << 1)
                + u64::from(marked),
            rgba,
        }
    }

    /// The board as it is drawn.
    pub(super) fn widgets(&mut self, screen: (f32, f32), spelling: Spelling) -> Vec<PlacedWidget> {
        let mut widgets = Vec::new();
        for cap in caps(spelling, self.capital) {
            let [left, top, wide, tall] = place(&cap, screen);
            let marked = self.marked(&cap);
            // As large as fits: the long keys are narrow on a narrow screen.
            let size_px =
                LABEL_PX.min(LABEL_PX * (wide - 4.0) / text_width_px(&cap.label, LABEL_PX));
            widgets.push(PlacedWidget {
                anchor: Anchor::TopLeft,
                offset_px: [left, top],
                widget: self.picture(wide, tall, marked),
            });
            let shade = if marked { 0.0 } else { 1.0 };
            widgets.push(PlacedWidget {
                anchor: Anchor::TopLeft,
                offset_px: [
                    left + (wide - text_width_px(&cap.label, size_px)) * 0.5,
                    top + tall * 0.5 - size_px * 0.6,
                ],
                widget: Widget::Text {
                    text: cap.label,
                    size_px,
                    color: [shade, shade, shade, 1.0],
                },
            });
        }
        widgets
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PHONE: (f32, f32) = (360.0, 640.0);

    #[test]
    fn every_key_is_on_the_screen_and_none_lies_over_another() {
        for screen in [PHONE, (1280.0, 720.0), (640.0, 360.0)] {
            let places: Vec<[f32; 4]> = caps(Spelling::Saying, false)
                .iter()
                .map(|cap| place(cap, screen))
                .collect();
            assert_eq!(places.len(), 45);
            for (index, [left, top, wide, tall]) in places.iter().enumerate() {
                assert!(*left >= 0.0 && left + wide <= screen.0);
                assert!(*top >= 0.0 && top + tall <= screen.1);
                for [x, y, w, h] in &places[index + 1..] {
                    assert!(
                        left + wide <= x + 0.01
                            || x + w <= left + 0.01
                            || top + tall <= y + 0.01
                            || y + h <= top + 0.01
                    );
                }
            }
        }
    }

    #[test]
    fn a_word_is_spelt_with_the_buttons_of_a_gamepad() {
        use GamepadButton::{DpadDown, DpadLeft, DpadRight, DpadUp, South, Start};
        let mut board = Board::default();
        let mut typed = Vec::new();
        // From 1 down to q, right to w; round the left edge to p.
        let presses = [
            DpadDown, South, DpadRight, South, DpadLeft, DpadLeft, South, DpadUp, DpadUp, South,
            Start,
        ];
        for button in presses {
            typed.extend(board.press(button, Spelling::Finding));
        }
        let keys = [Key::Q, Key::W, Key::P, Key::Enter, Key::Enter];
        assert_eq!(typed, keys.map(Stroke::from));
    }

    #[test]
    fn a_stick_held_over_moves_on_by_itself() {
        let mut board = Board::default();
        for _ in 0..20 {
            board.lean((1.0, 0.1), 1.0 / 60.0, Spelling::Finding);
        }
        // At once, and then again after a while.
        assert_eq!((board.row, board.column), (0, 1));
        for _ in 0..30 {
            board.lean((1.0, 0.1), 1.0 / 60.0, Spelling::Finding);
        }
        assert!((3..6).contains(&board.column), "{}", board.column);
        board.lean((0.0, 0.0), 1.0 / 60.0, Spelling::Finding);
        board.lean((0.0, -1.0), 1.0 / 60.0, Spelling::Finding);
        assert_eq!(board.row, 1);
    }

    #[test]
    fn a_finger_types_the_key_it_lands_on() {
        let mut board = Board::default();
        for cap in caps(Spelling::Finding, false) {
            let [left, top, wide, tall] = place(&cap, PHONE);
            let middle = (left + wide * 0.5, top + tall * 0.5);
            let typed = board.touch(middle, PHONE, Spelling::Finding);
            assert_eq!(typed, Some(cap.stroke));
            assert!(board.marked(&cap));
        }
        assert_eq!(board.touch((180.0, 20.0), PHONE, Spelling::Finding), None);
    }

    #[test]
    fn a_sentence_has_a_capital_and_a_question_mark() {
        let mut board = Board::default();
        let mut tap = |label: &str| {
            let caps = caps(Spelling::Writing, board.capital);
            let cap = caps.iter().find(|cap| cap.label == label).unwrap();
            let [left, top, wide, tall] = place(cap, PHONE);
            let middle = (left + wide * 0.5, top + tall * 0.5);
            board.touch(middle, PHONE, Spelling::Writing)
        };
        let stroke = |key, shifted| Some(Stroke { key, shifted });
        assert_eq!(tap("Aa"), None);
        assert_eq!(tap("Q"), stroke(Key::Q, true));
        // Only the next letter is one.
        assert_eq!(tap("q"), stroke(Key::Q, false));
        assert_eq!(tap("'"), stroke(Key::Quote, false));
        assert_eq!(tap("?"), stroke(Key::Slash, true));
        assert_eq!(tap("Aa"), None);
        assert_eq!(tap("!"), stroke(Key::Digit1, true));
        // What is said to the server begins with a stroke.
        let said = caps(Spelling::Saying, false);
        assert!(said.iter().any(|cap| cap.label == "/"));
        assert!(said.iter().any(|cap| cap.label == "?"));
    }
}
