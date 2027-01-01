//! Choosing on the wheel of what can be held: with a direction from a mouse, a stick or a
//! finger, or a step at a time.
//!
//! The control that opens it is held, a direction points at something, and letting go takes
//! it. Whoever lets go without having pointed at anything keeps the wheel open and chooses in
//! their own time, which takes one hand and one press at a time.

use super::{Moment, digit_key, touch};
use crate::play::{is_wheel, on_ring, reach_px, toward};
use ow_port_platform::{InputEvent, Key, PointerButton};

/// How far a mouse moves before it points at anything, and how far its movement is kept, in
/// logical pixels: a short way back is enough to point elsewhere.
const POINTS_FROM_PX: f32 = 14.0;
const KEPT_PX: f32 = 60.0;
/// How long a button that does something else when it is tapped is held for the wheel, in
/// seconds.
pub(super) const HELD_S: f64 = 0.25;

/// Where somebody is on the wheel.
#[derive(Debug, Default)]
pub(super) struct Ring {
    /// Whether the key that opens it is down.
    is_held: bool,
    /// Whether a key that makes another of it is.
    with_alt: bool,
    /// How far a mouse has moved since, right and down, in logical pixels.
    moved: (f32, f32),
    /// Whether anything was pointed at since.
    has_pointed: bool,
    /// Which choice is marked, by its place on the ring.
    at: Option<usize>,
    /// The line under the heading and the first below it, which tell one page from another.
    page: Option<String>,
}

/// The keys of the choices on the ring, and the line each is on.
fn choices(moment: &Moment<'_>) -> Vec<(usize, Key)> {
    if !is_wheel(moment.panel) {
        return Vec::new();
    }
    let lines = on_ring(moment.panel).into_iter();
    lines
        .filter_map(|line| {
            let (number, _) = moment.panel.get(line)?.split_once(' ')?;
            Some((line, digit_key(number)?))
        })
        .collect()
}

impl Ring {
    /// Whether the wheel is open.
    pub(super) fn is_open(moment: &Moment<'_>) -> bool {
        is_wheel(moment.panel)
    }

    /// Takes in which wheel is open: another page begins with nothing marked.
    pub(super) fn follow(&mut self, moment: &Moment<'_>) {
        let first = moment.panel.get(2).filter(|_| Self::is_open(moment));
        if self.page.as_ref() != first {
            self.page = first.cloned();
            self.at = None;
            self.has_pointed = false;
        }
    }

    pub(super) fn let_go(&mut self) {
        (self.is_held, self.with_alt) = (false, false);
    }

    /// The control that opens the wheel was pressed.
    pub(super) fn hold(&mut self) {
        self.is_held = true;
        self.moved = (0.0, 0.0);
        self.has_pointed = false;
    }

    /// Points from the middle of the wheel, right and down.
    pub(super) fn point(&mut self, way: (f32, f32), moment: &Moment<'_>) {
        if let Some(at) = toward(way, choices(moment).len()) {
            self.at = Some(at);
            self.has_pointed = true;
        }
    }

    /// Goes one further round, or one back.
    pub(super) fn step(&mut self, goes_back: bool, moment: &Moment<'_>) {
        let count = choices(moment).len();
        if count == 0 {
            return;
        }
        self.at = Some(match self.at {
            None => 0,
            Some(at) if goes_back => (at + count - 1) % count,
            Some(at) => (at + 1) % count,
        });
    }

    /// The key of what is marked.
    pub(super) fn chosen(&self, moment: &Moment<'_>) -> Option<Key> {
        choices(moment).get(self.at?).map(|(_, key)| *key)
    }

    /// The control that opened it was let go: the key of what was pointed at, if anything was.
    pub(super) fn release(&mut self, moment: &Moment<'_>) -> Option<Key> {
        self.is_held = false;
        self.chosen(moment).filter(|_| self.has_pointed)
    }

    /// The line of the open wheel that is marked, counted from 0.
    pub(super) fn at_line(&self, moment: &Moment<'_>) -> Option<usize> {
        choices(moment).get(self.at?).map(|(line, _)| *line)
    }

    /// The key of what is at a place on the screen, in logical pixels: that of a choice on the
    /// ring, or the one that closes the wheel in its middle. `None` outside it.
    pub(super) fn key_at(at: (f32, f32), moment: &Moment<'_>) -> Option<Key> {
        if !Self::is_open(moment) {
            return None;
        }
        let way = from_middle(at, moment);
        let high_px = touch::size(moment.viewport).1;
        let (inner_px, outer_px) = reach_px(high_px, moment.text_scale);
        let far_px = way.0.hypot(way.1);
        if far_px < inner_px {
            return Some(Key::Digit0);
        }
        let choices = choices(moment);
        let chosen = toward(way, choices.len()).filter(|_| far_px <= outer_px)?;
        choices.get(chosen).map(|(_, key)| *key)
    }

    /// Takes in what a keyboard or a mouse did. Returns whether that was for the wheel, and the
    /// key of what it chose. `opens` is the key that opens the wheel.
    pub(super) fn take(
        &mut self,
        event: &InputEvent,
        moment: &Moment<'_>,
        opens: Key,
    ) -> (bool, Option<Key>) {
        self.follow(moment);
        let is_open = Self::is_open(moment);
        match *event {
            InputEvent::Key {
                key: Key::AltLeft | Key::AltRight,
                pressed,
            } => {
                self.with_alt = pressed;
                (false, None)
            }
            InputEvent::Key { key, pressed } if key == opens => {
                if !pressed {
                    let was_held = self.is_held;
                    let chosen = self.release(moment).filter(|_| was_held && is_open);
                    return (chosen.is_some(), chosen);
                }
                // With Alt it is for the windows of the desktop, and a key that is held repeats.
                if self.with_alt || self.is_held {
                    return (true, None);
                }
                self.hold();
                (false, None)
            }
            InputEvent::PointerMoved { dx, dy } if is_open || self.is_held => {
                let (x, y) = (self.moved.0 + dx, self.moved.1 + dy);
                let far_px = x.hypot(y);
                let share = (KEPT_PX / far_px.max(1e-3)).min(1.0);
                self.moved = (x * share, y * share);
                if is_open && far_px >= POINTS_FROM_PX {
                    self.point(self.moved, moment);
                }
                (true, None)
            }
            InputEvent::PointerAt { x, y } if is_open => {
                if Self::key_at((x, y), moment).is_some_and(|key| key != Key::Digit0) {
                    self.point(from_middle((x, y), moment), moment);
                }
                (false, None)
            }
            InputEvent::PointerButton { button, pressed } if is_open => {
                let chosen = match button {
                    PointerButton::Primary => self.chosen(moment),
                    PointerButton::Secondary => Some(Key::Digit0),
                    PointerButton::Middle => None,
                };
                (true, chosen.filter(|_| pressed))
            }
            InputEvent::Key { key, pressed: true } if is_open => match key {
                Key::ArrowDown | Key::ArrowRight => {
                    self.step(false, moment);
                    (true, None)
                }
                Key::ArrowUp | Key::ArrowLeft => {
                    self.step(true, moment);
                    (true, None)
                }
                Key::Enter => (true, self.chosen(moment)),
                _ => (false, None),
            },
            _ => (false, None),
        }
    }
}

/// How far a place on the screen is from its middle, right and down, in logical pixels.
pub(super) fn from_middle((x, y): (f32, f32), moment: &Moment<'_>) -> (f32, f32) {
    let (wide_px, high_px) = touch::size(moment.viewport);
    (x - wide_px * 0.5, y - high_px * 0.5)
}
