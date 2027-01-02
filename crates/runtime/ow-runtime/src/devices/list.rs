//! Choosing from an open list with a mouse, or with the arrows and Enter.

use super::{Moment, digit_key, touch};
use crate::play::{Hud, panel_line_at_px};
use ow_port_platform::{InputEvent, Key, PointerButton};

/// How much of the window's width a list's lines can be pointed at, as a share of it.
const LIST_WIDTH: f32 = 0.6;

/// The mark a keyboard and a mouse move in an open list. There is none until the arrows are
/// used or a line is pointed at: whoever chooses by number needs none.
#[derive(Debug, Default)]
pub(super) struct Marker {
    /// Which choice it is at, counted from 0.
    at: Option<usize>,
    /// The heading of the list it is in.
    list: String,
    /// Where the pointer last was, in logical pixels from the top left.
    pointer: Option<(f32, f32)>,
}

impl Marker {
    /// Follows the list that is open. In another one the mark begins again: under the
    /// pointer if that is what moved it, or at the top.
    fn follow(&mut self, moment: &Moment<'_>, from_right: bool) {
        let heading = moment.panel.first().map_or("", String::as_str);
        if self.list == heading {
            return;
        }
        heading.clone_into(&mut self.list);
        self.at = self
            .at
            .map(|_| self.under_pointer(moment, from_right).unwrap_or(0));
    }

    /// The choice the pointer is over.
    fn under_pointer(&self, moment: &Moment<'_>, from_right: bool) -> Option<usize> {
        let (x, y) = self.pointer?;
        let (width, _) = touch::size(moment.viewport);
        let x = if from_right { width - x } else { x };
        if !(0.0..width * LIST_WIDTH).contains(&x) {
            return None;
        }
        let crowded = Hud::is_crowded(false, moment.viewport, moment.text_scale);
        let line = panel_line_at_px(y / moment.text_scale, crowded, moment.panel.len())?;
        moment.choices().iter().position(|(on, _)| *on == line)
    }

    /// Takes in what a keyboard or a mouse did. Returns whether that was for the list, and
    /// the key of what it chose. `from_right` is whether the list is at the right.
    pub(super) fn take(
        &mut self,
        event: &InputEvent,
        moment: &Moment<'_>,
        from_right: bool,
    ) -> (bool, Option<Key>) {
        if let InputEvent::PointerAt { x, y } = *event {
            self.pointer = Some((x, y));
        }
        self.follow(moment, from_right);
        let choices = moment.choices();
        let Some(last) = choices.len().checked_sub(1) else {
            return (false, None);
        };
        let key_at = |at: usize| choices.get(at).map(|(_, key)| *key);
        match *event {
            InputEvent::PointerAt { .. } => {
                self.at = self.under_pointer(moment, from_right).or(self.at);
                (false, None)
            }
            InputEvent::PointerButton { button, pressed } => {
                let chosen = match button {
                    PointerButton::Primary => {
                        self.under_pointer(moment, from_right).and_then(key_at)
                    }
                    // The other button goes back, where there is a way back.
                    PointerButton::Secondary => {
                        let back = digit_key("0");
                        choices
                            .iter()
                            .map(|(_, key)| Some(*key))
                            .find(|key| *key == back)
                            .flatten()
                    }
                    PointerButton::Middle => None,
                };
                (pressed, chosen.filter(|_| pressed))
            }
            InputEvent::Key { key, pressed: true } => {
                let at = self.at.map(|at| at.min(last));
                match key {
                    Key::ArrowDown => self.at = Some(at.map_or(0, |at| (at + 1) % (last + 1))),
                    Key::ArrowUp => self.at = Some(at.map_or(last, |at| (at + last) % (last + 1))),
                    Key::Enter => return (true, at.and_then(key_at)),
                    _ => return (false, None),
                }
                (true, None)
            }
            _ => (false, None),
        }
    }

    /// The line of the open list the mark is at, counted from 0.
    pub(super) fn at_line(&self, moment: &Moment<'_>) -> Option<usize> {
        let heading = moment.panel.first()?;
        let at = self.at.filter(|_| self.list == *heading)?;
        let choices = moment.choices();
        let last = choices.len().checked_sub(1)?;
        choices.get(at.min(last)).map(|(line, _)| *line)
    }
}

#[cfg(test)]
mod tests {
    use super::super::Aside;
    use super::*;
    use ow_port_platform::Viewport;

    const SHOP: [&str; 5] = ["Shop", "Hats", "1 Red hat", "2 Blue hat", "0 Leave"];

    fn aside(lines: &[&str]) -> Aside {
        Aside {
            list: lines.iter().map(|line| (*line).to_owned()).collect(),
            ..Aside::default()
        }
    }

    fn press(key: Key) -> InputEvent {
        InputEvent::Key { key, pressed: true }
    }

    fn click(button: PointerButton) -> InputEvent {
        InputEvent::PointerButton {
            button,
            pressed: true,
        }
    }

    #[test]
    fn the_arrows_go_round_a_list_and_enter_chooses() {
        let shop = aside(&SHOP);
        let moment = Moment::of(None, Viewport::default(), &shop);
        let mut marker = Marker::default();
        let mut take = |key| marker.take(&press(key), &moment, false);
        assert_eq!(take(Key::Enter), (true, None), "nothing is marked yet");
        assert_eq!(take(Key::ArrowDown), (true, None));
        assert_eq!(take(Key::Enter), (true, Some(Key::Digit1)));
        take(Key::ArrowUp);
        assert_eq!(take(Key::Enter), (true, Some(Key::Digit0)));
        take(Key::ArrowDown);
        take(Key::ArrowDown);
        assert_eq!(take(Key::Enter), (true, Some(Key::Digit2)));
        assert_eq!(take(Key::W), (false, None), "whoever shops can walk away");
        assert_eq!(marker.at_line(&moment), Some(3));
        // In the next list it is at the top, and with none open it takes nothing.
        let next = aside(&["Hats", "", "1 Wear it", "0 Back"]);
        let moment = Moment::of(None, Viewport::default(), &next);
        let enter = marker.take(&press(Key::Enter), &moment, false);
        assert_eq!(enter, (true, Some(Key::Digit1)));
        let none = Aside::default();
        let moment = Moment::of(None, Viewport::default(), &none);
        let enter = marker.take(&press(Key::Enter), &moment, false);
        assert_eq!((enter, marker.at_line(&moment)), ((false, None), None));
    }

    #[test]
    fn a_line_is_clicked_where_it_is_drawn() {
        let shop = aside(&SHOP);
        for (width_px, height_px, text_scale) in
            [(1280, 720, 1.0), (1920, 1080, 2.0), (740, 360, 0.9)]
        {
            let viewport = Viewport {
                width_px,
                height_px,
                scale_factor: 1.0,
            };
            let mut hud = Hud::new();
            hud.set_crowded(Hud::is_crowded(false, viewport, text_scale));
            let mut drawn = hud.list_widgets(&shop.list);
            Hud::enlarge(&mut drawn, text_scale);
            let moment = Moment::of(None, viewport, &shop).scaled(text_scale);
            for (line, key) in [(2, Key::Digit1), (3, Key::Digit2), (4, Key::Digit0)] {
                let [x, y] = drawn[line].offset_px;
                for from_right in [false, true] {
                    let x = x + 30.0;
                    let at = InputEvent::PointerAt {
                        x: if from_right { width_px as f32 - x } else { x },
                        y: y + 9.0 * text_scale,
                    };
                    let mut marker = Marker::default();
                    marker.take(&at, &moment, from_right);
                    assert_eq!(marker.at_line(&moment), Some(line));
                    let clicked = marker.take(&click(PointerButton::Primary), &moment, from_right);
                    assert_eq!(clicked, (true, Some(key)));
                }
            }
            let mut marker = Marker::default();
            let away = InputEvent::PointerAt {
                x: width_px as f32 * 0.5,
                y: 5.0,
            };
            marker.take(&away, &moment, false);
            let clicked = marker.take(&click(PointerButton::Primary), &moment, false);
            assert_eq!(clicked, (true, None));
            let back = marker.take(&click(PointerButton::Secondary), &moment, false);
            assert_eq!(back, (true, Some(Key::Digit0)));
        }
    }
}
