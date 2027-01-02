//! Pins the player puts on the map, and how far apart they are.

use crate::earth::friends::{FRIEND_COLOR, MARK_COLOR, overlap};
use crate::earth::guide::ShopSign;
use crate::earth::labels::{NAME_COLOR, project};
use crate::play::{BAR_WIDE_PX, text_width_px};
use ow_geo::{Geodetic, great_circle_distance_m};
use ow_math::DVec3;
use ow_port_platform::{InputEvent, PointerButton, Viewport};
use ow_port_ui::{Anchor, PlacedWidget, Widget};
use ow_viewer::ground_at;
use ow_world::View;

/// The most pins there can be.
pub const MAX_PINS: usize = 9;
/// How far the pointer may move between a press and its release for it to be a
/// click and not a drag, in logical pixels.
const CLICK_WITHIN_PX: f32 = 6.0;
/// How near a pin a click takes it out again, in logical pixels.
const PIN_REACH_PX: f32 = 14.0;
/// The height of the text at a pin, in logical pixels.
const PIN_TEXT_PX: f32 = 15.0;
/// How high a bar with its words is, in logical pixels.
const BAR_TALL_PX: f32 = 28.0;
/// The width of an average letter as a fraction of the text height.
const LETTER_WIDTH: f32 = 0.55;
/// The colour of pins: a red no place name has.
const PIN_COLOR: [f32; 4] = [1.0, 0.45, 0.4, 1.0];
/// Distances under this are given in metres, and in kilometres from there on.
const KILOMETRES_FROM_M: f64 = 1_000.0;

/// A place the player marked.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pin {
    number: usize,
    /// Where it is, on the ground.
    at: Geodetic,
}

/// What came of a click or a key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pinned {
    /// A pin with this number was put in.
    In(usize),
    /// The pin with this number was taken out.
    Out(usize),
    /// There are as many as there can be.
    Full,
    /// A place that was there already was clicked on: which of those that were given.
    There(usize),
}

impl Pinned {
    /// What to tell the player.
    pub fn words(&self) -> String {
        match self {
            Self::In(number) => format!("Pin {number} is in the map"),
            Self::Out(number) => format!("Pin {number} is out of the map"),
            Self::Full => format!("The map has room for {MAX_PINS} pins"),
            Self::There(_) => String::new(),
        }
    }
}

/// The pins in a player's map, in the order they were put in.
#[derive(Debug, Clone, Default)]
pub struct Pins {
    pins: Vec<Pin>,
    /// Where the pointer is, in logical pixels from the top left.
    pointer: Option<[f32; 2]>,
    /// While a button is held: how far the pointer has moved, in logical pixels.
    pressed: Option<f32>,
}

/// A distance in words.
pub(super) fn far(distance_m: f64) -> String {
    if distance_m.round() < KILOMETRES_FROM_M {
        format!("{distance_m:.0} m")
    } else {
        format!("{:.2} km", distance_m / 1_000.0)
    }
}

/// What a text placed from the top left covers: its left, top, right and bottom, in
/// logical pixels.
pub(super) fn covers(placed: &PlacedWidget) -> Option<[f32; 4]> {
    let (Anchor::TopLeft, Widget::Text { text, size_px, .. }) = (placed.anchor, &placed.widget)
    else {
        return None;
    };
    let [left, top] = placed.offset_px;
    let width = text.chars().count() as f32 * size_px * LETTER_WIDTH;
    Some([left, top, left + width, top + size_px])
}

/// Takes away the names of the town, or of the world from above, that would be read through
/// what a player is told at the sides or low in the middle of a window so many logical pixels
/// wide and high, such as their speed, the small map, what they can do and the buttons of a
/// touch screen: neither could be read. Pins, marks and the names of
/// people, which have colours of their own, stay, for they also say where something is.
pub(super) fn clear_of_told<'a>(
    names: &mut Vec<PlacedWidget>,
    told: impl Iterator<Item = &'a PlacedWidget>,
    (wide_px, high_px): (f32, f32),
) {
    let taken: Vec<[f32; 4]> = told
        .filter_map(|placed| {
            let (wide, high) = match &placed.widget {
                // What is broken over two lines has a widget for each.
                Widget::Text { text, size_px, .. } => (text_width_px(text, *size_px), *size_px),
                Widget::Image {
                    width_px,
                    height_px,
                    ..
                } => (*width_px as f32, *height_px as f32),
                Widget::Progress { .. } => (BAR_WIDE_PX, BAR_TALL_PX),
                Widget::Button { .. } => return None,
            };
            let [x, y] = placed.offset_px;
            let (left, top) = match placed.anchor {
                Anchor::TopLeft => (x, y),
                Anchor::TopRight => (wide_px + x - wide, y),
                Anchor::BottomRight => (wide_px + x - wide, high_px + y - high),
                Anchor::BottomCenter => (wide_px * 0.5 + x, high_px + y - high),
                _ => return None,
            };
            Some([left, top, left + wide, top + high])
        })
        .collect();
    let says_where = |name: &PlacedWidget| match &name.widget {
        Widget::Text { color, .. } => {
            [PIN_COLOR, MARK_COLOR, FRIEND_COLOR, NAME_COLOR].contains(color)
        }
        _ => true,
    };
    names.retain(|name| {
        says_where(name)
            || covers(name).is_none_or(|place| !taken.iter().any(|other| overlap(&place, other)))
    });
}

/// The place on the ground seen at a point of the screen, in logical pixels from
/// the top left. `ground_m` gives the height of the ground at a latitude and
/// longitude in radians. `None` where only sky is seen.
pub fn place_at(
    screen_px: [f32; 2],
    view: &View,
    viewport: Viewport,
    ground_m: &dyn Fn(f64, f64) -> Option<f64>,
) -> Option<Geodetic> {
    ground_at(
        view.position,
        way_through(screen_px, view, viewport)?,
        ground_m,
    )
}

/// The unit vector from the eye through a point of the screen, in logical pixels from
/// the top left, in Earth-centred axes.
pub(super) fn way_through(screen_px: [f32; 2], view: &View, viewport: Viewport) -> Option<DVec3> {
    let scale = f64::from(viewport.scale_factor.max(0.1));
    let share = |at: f32, whole_px: u32| {
        let whole = f64::from(whole_px) / scale;
        (whole > 0.0).then(|| f64::from(at) / whole * 2.0 - 1.0)
    };
    let x = share(screen_px[0], viewport.width_px)?;
    let y = -share(screen_px[1], viewport.height_px)?;
    let forward = view.forward.try_normalize()?;
    let right = forward.cross(view.up).try_normalize()?;
    let up = right.cross(forward);
    let half_height = (view.fov_y_rad / 2.0).tan();
    (forward + right * (x * half_height * view.aspect_ratio) + up * (y * half_height))
        .try_normalize()
}

impl Pins {
    /// Puts a pin in at a place.
    pub fn add(&mut self, at: Geodetic) -> Pinned {
        let free = (1..=MAX_PINS).find(|number| self.pins.iter().all(|pin| pin.number != *number));
        let Some(number) = free else {
            return Pinned::Full;
        };
        self.pins.push(Pin { number, at });
        Pinned::In(number)
    }

    /// Takes the last pin out, and gives its number.
    pub fn take_last(&mut self) -> Option<Pinned> {
        self.pins.pop().map(|pin| Pinned::Out(pin.number))
    }

    /// Takes all pins out.
    pub fn clear(&mut self) {
        self.pins.clear();
    }

    /// Follows the pointer. A click on a pin takes it out, and one anywhere
    /// else on the ground puts one in, while `open` says that the map is
    /// what is clicked on. One on any of the places in `known`, which the map shows
    /// too, chooses that.
    pub fn follow(
        &mut self,
        input: &[InputEvent],
        open: bool,
        view: &View,
        viewport: Viewport,
        known: &[Geodetic],
        ground_m: &dyn Fn(f64, f64) -> Option<f64>,
    ) -> Option<Pinned> {
        let mut came = None;
        for event in input {
            match *event {
                InputEvent::PointerAt { x, y } => self.pointer = Some([x, y]),
                InputEvent::PointerMoved { dx, dy } => {
                    if let Some(moved) = &mut self.pressed {
                        *moved += dx.hypot(dy);
                    }
                }
                InputEvent::PointerButton {
                    button: PointerButton::Primary,
                    pressed: true,
                } => self.pressed = open.then_some(0.0),
                InputEvent::PointerButton {
                    button: PointerButton::Primary,
                    pressed: false,
                } => {
                    let clicked = self.pressed.take().is_some_and(|px| px <= CLICK_WITHIN_PX);
                    if let (true, Some(at)) = (clicked && open, self.pointer) {
                        came = self.click(at, view, viewport, known, ground_m).or(came);
                    }
                }
                InputEvent::Focus { focused: false } => self.pressed = None,
                _ => {}
            }
        }
        came
    }

    fn click(
        &mut self,
        at_px: [f32; 2],
        view: &View,
        viewport: Viewport,
        known: &[Geodetic],
        ground_m: &dyn Fn(f64, f64) -> Option<f64>,
    ) -> Option<Pinned> {
        let is_there = |at: Geodetic| {
            project(view, viewport, at.to_ecef())
                .is_some_and(|(px, _)| (px[0] - at_px[0]).hypot(px[1] - at_px[1]) <= PIN_REACH_PX)
        };
        let hit = self.pins.iter().position(|pin| is_there(pin.at));
        if let Some(hit) = hit {
            return Some(Pinned::Out(self.pins.remove(hit).number));
        }
        if let Some(known) = known.iter().position(|at| is_there(*at)) {
            return Some(Pinned::There(known));
        }
        Some(self.add(place_at(at_px, view, viewport, ground_m)?))
    }

    /// The pins as places that can be found by name and gone to.
    pub fn signs(&self) -> Vec<ShopSign> {
        self.pins
            .iter()
            .map(|pin| ShopSign {
                name: format!("Pin {}", pin.number),
                at: pin.at,
                sort: None,
            })
            .collect()
    }

    /// How far it is from the last pin but one to the last, how much higher
    /// it is there, and how far it is along all of them. Empty for fewer
    /// than two.
    pub fn measure(&self) -> String {
        let [.., from, to] = self.pins.as_slice() else {
            return String::new();
        };
        let climb_m = (to.at.height_m - from.at.height_m).round();
        let mut words = format!(
            "Pin {} to pin {}: {}, {}",
            from.number,
            to.number,
            far(great_circle_distance_m(from.at, to.at)),
            if climb_m == 0.0 {
                "level".to_owned()
            } else if climb_m > 0.0 {
                format!("{climb_m:.0} m up")
            } else {
                format!("{:.0} m down", -climb_m)
            }
        );
        if self.pins.len() > 2 {
            let along: f64 = self
                .pins
                .iter()
                .zip(self.pins.iter().skip(1))
                .map(|(a, b)| great_circle_distance_m(a.at, b.at))
                .sum();
            words.push_str(&format!(". Along all {}: {}", self.pins.len(), far(along)));
        }
        words
    }

    /// Adds the pins to the names on the screen. A name in the way of one goes.
    pub fn write_over(&self, names: &mut Vec<PlacedWidget>, view: &View, viewport: Viewport) {
        let pins = self.widgets(view, viewport);
        let taken: Vec<[f32; 4]> = pins.iter().filter_map(covers).collect();
        names.retain(|name| {
            covers(name).is_none_or(|n| {
                !taken
                    .iter()
                    .any(|t| n[0] < t[2] && t[0] < n[2] && n[1] < t[3] && t[1] < n[3])
            })
        });
        names.extend(pins);
    }

    /// The pins as they are seen: a cross at each, and its number and height
    /// over it.
    pub fn widgets(&self, view: &View, viewport: Viewport) -> Vec<PlacedWidget> {
        let text = |text: String, middle: [f32; 2]| PlacedWidget {
            anchor: Anchor::TopLeft,
            offset_px: [
                middle[0] - text.chars().count() as f32 * PIN_TEXT_PX * LETTER_WIDTH / 2.0,
                middle[1] - PIN_TEXT_PX / 2.0,
            ],
            widget: Widget::Text {
                text,
                size_px: PIN_TEXT_PX,
                color: PIN_COLOR,
            },
        };
        self.pins
            .iter()
            .filter_map(|pin| {
                let ([x, y], _) = project(view, viewport, pin.at.to_ecef())?;
                Some([
                    text("+".to_owned(), [x, y]),
                    text(
                        format!("Pin {}, {:.0} m", pin.number, pin.at.height_m),
                        [x, y - PIN_TEXT_PX],
                    ),
                ])
            })
            .flatten()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::earth::{CameraPose, FlyCamera};

    const SCREEN: Viewport = Viewport {
        width_px: 1_600,
        height_px: 1_200,
        scale_factor: 2.0,
    };

    /// Straight down on the pier from a height in metres.
    fn above(height_m: f64) -> View {
        FlyCamera::new(CameraPose::from_degrees(
            34.01, -118.5, height_m, 0.0, -89.0,
        ))
        .view(SCREEN)
    }

    #[test]
    fn no_name_is_read_through_what_a_player_is_told() {
        let text = |anchor, offset_px, text: &str| PlacedWidget {
            anchor,
            offset_px,
            widget: Widget::Text {
                text: text.to_owned(),
                size_px: 16.0,
                color: [1.0; 4],
            },
        };
        let map = PlacedWidget {
            anchor: Anchor::BottomRight,
            offset_px: [-12.0, -60.0],
            widget: Widget::Image {
                width_px: 150,
                height_px: 150,
                revision: 0,
                rgba: Vec::new().into(),
            },
        };
        let told = [
            text(Anchor::TopLeft, [12.0, 70.0], "0.0 m/s"),
            text(Anchor::TopRight, [-12.0, 40.0], "12:00"),
            text(Anchor::BottomCenter, [-60.0, -90.0], "Drag to move"),
            map,
        ];
        let name = |x, y| text(Anchor::TopLeft, [x, y], "Dune Goods");
        let mut pin = name(40.0, 78.0);
        if let Widget::Text { color, .. } = &mut pin.widget {
            *color = PIN_COLOR;
        }
        let mut names = vec![
            pin.clone(),
            name(40.0, 78.0),
            name(700.0, 45.0),
            name(600.0, 420.0),
            name(360.0, 500.0),
            name(40.0, 100.0),
            name(360.0, 460.0),
        ];
        clear_of_told(&mut names, told.iter(), (800.0, 600.0));
        assert_eq!(names, [pin, name(40.0, 100.0), name(360.0, 460.0)]);
    }

    #[test]
    fn a_name_under_a_pin_goes_and_the_others_stay() {
        let mut pins = Pins::default();
        pins.add(Geodetic::from_degrees(34.01, -118.5, 0.0));
        let view = above(2_000.0);
        let mut names = pins.widgets(&view, SCREEN);
        names.push(PlacedWidget {
            offset_px: [5.0, 5.0],
            ..names[0].clone()
        });
        pins.write_over(&mut names, &view, SCREEN);
        assert_eq!(names.len(), 3);
        assert_eq!(names[0].offset_px, [5.0, 5.0]);
    }

    fn click(x: f32, y: f32) -> Vec<InputEvent> {
        let button = |pressed| InputEvent::PointerButton {
            button: PointerButton::Primary,
            pressed,
        };
        vec![InputEvent::PointerAt { x, y }, button(true), button(false)]
    }

    #[test]
    fn a_click_puts_a_pin_where_it_is_then_seen() {
        for height_m in [1_500.0, 2.0e6] {
            let view = above(height_m);
            let at = place_at([500.0, 130.0], &view, SCREEN, &|_, _| Some(60.0)).unwrap();
            assert!((at.height_m - 60.0).abs() < 1e-9);
            let (px, _) = project(&view, SCREEN, at.to_ecef()).unwrap();
            assert!(
                (px[0] - 500.0).hypot(px[1] - 130.0) < 0.5,
                "{px:?} from {height_m} m"
            );
        }
        // Beside the globe there is nothing to put one in.
        let space = above(5.0e7);
        assert_eq!(place_at([1.0, 1.0], &space, SCREEN, &|_, _| None), None);
    }

    #[test]
    fn a_second_click_takes_a_pin_out_and_a_drag_does_nothing() {
        let view = above(1_500.0);
        let mut pins = Pins::default();
        let mut follow = |input: &[InputEvent], open| {
            let came = pins.follow(input, open, &view, SCREEN, &[], &|_, _| Some(0.0));
            (came, pins.signs().len())
        };
        assert_eq!(follow(&click(300.0, 300.0), false), (None, 0));
        assert_eq!(follow(&click(300.0, 300.0), true), (Some(Pinned::In(1)), 1));
        assert_eq!(follow(&click(500.0, 300.0), true), (Some(Pinned::In(2)), 2));
        let mut dragged = click(400.0, 100.0);
        dragged.insert(2, InputEvent::PointerMoved { dx: 30.0, dy: 0.0 });
        assert_eq!(follow(&dragged, true), (None, 2));
        assert_eq!(
            follow(&click(304.0, 303.0), true),
            (Some(Pinned::Out(1)), 1)
        );
        // Its number is given out again.
        assert_eq!(follow(&click(100.0, 300.0), true), (Some(Pinned::In(1)), 2));
    }

    #[test]
    fn distances_and_heights_are_told() {
        let mut pins = Pins::default();
        pins.add(Geodetic::from_degrees(34.0, -118.5, 10.0));
        assert_eq!(pins.measure(), "");
        // A thousandth of a degree north is 111 m.
        pins.add(Geodetic::from_degrees(34.001, -118.5, 22.0));
        assert_eq!(pins.measure(), "Pin 1 to pin 2: 111 m, 12 m up");
        pins.add(Geodetic::from_degrees(34.021, -118.5, 2.0));
        assert_eq!(
            pins.measure(),
            "Pin 2 to pin 3: 2.22 km, 20 m down. Along all 3: 2.34 km"
        );
    }

    #[test]
    fn there_are_only_so_many() {
        let mut pins = Pins::default();
        for number in 1..=MAX_PINS {
            assert_eq!(
                pins.add(Geodetic::from_degrees(34.0, -118.5, 0.0)),
                Pinned::In(number)
            );
        }
        assert_eq!(
            pins.add(Geodetic::from_degrees(34.0, -118.5, 0.0)),
            Pinned::Full
        );
    }

    #[test]
    fn a_place_that_is_there_already_is_chosen_and_gets_no_pin() {
        let view = above(3_000.0);
        let mut pins = Pins::default();
        let known = [Geodetic::from_degrees(34.01, -118.5, 0.0)];
        let (px, _) = project(&view, SCREEN, known[0].to_ecef()).unwrap();
        let click = |x: f32, pressed: bool| {
            [
                InputEvent::PointerAt { x, y: px[1] },
                InputEvent::PointerButton {
                    button: PointerButton::Primary,
                    pressed,
                },
            ]
        };
        let mut came = |x: f32| {
            let input = [click(x, true), click(x, false)].concat();
            pins.follow(&input, true, &view, SCREEN, &known, &|_, _| Some(0.0))
        };
        assert_eq!(came(px[0]), Some(Pinned::There(0)));
        assert_eq!(came(px[0] + 200.0), Some(Pinned::In(1)));
    }
}
