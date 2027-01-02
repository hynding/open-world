//! Heights measured between the pins in a map, and the list to put pins in and take them out
//! without a mouse.

use crate::earth::pins::{Pins, far};
use crate::play::text_width_px;
use ow_geo::{Geodetic, great_circle_distance_m};
use ow_port_platform::Key;
use ow_port_ui::{Anchor, PlacedWidget, Widget};
use std::sync::Arc;

/// How many places the heights are read at, one to each column of the picture.
const PLACES: usize = 240;
/// How high the picture is, in logical pixels.
const HIGH_PX: u32 = 84;
/// The least difference in height it shows from top to bottom, in metres, so that a level
/// street does not look like a range of hills.
const LEAST_SPAN_M: f64 = 12.0;
/// The least stretch a slope is told of, in metres: a kerb is no slope.
const SLOPE_OVER_M: f64 = 20.0;
/// How long the heights are kept before they are read again, in seconds: finer ground may have
/// come.
const KEPT_S: f64 = 1.0;
/// How far the picture is from the left and from the lower edge, and how large its words are,
/// in logical pixels.
const AT_PX: [f32; 2] = [14.0, -92.0];
const WORDS_PX: f32 = 14.0;
/// The colours of what is behind, of the ground, of what is built and of the pins, in sRGB and
/// alpha.
const BEHIND: [u8; 4] = [12, 16, 22, 150];
const GROUND: [u8; 4] = [120, 170, 96, 235];
const BUILT: [u8; 4] = [196, 176, 150, 235];
const AT_PIN: [u8; 4] = [255, 115, 102, 255];
const WORDS: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
/// What the picture is known by, clear of those of other things.
const REVISION: u64 = 7 << 40;
/// A lower window than this is that of a phone, in logical pixels.
const LOW_PX: f32 = 520.0;
/// The size of what is told at the top, in logical pixels, and how much longer it may be in
/// another language.
const TOLD_PX: f32 = 18.0;
const LONGER: f32 = 1.3;

/// The first line of the list.
pub const SURVEY_HEADING: &str = "Pins and heights";

/// What a line of the list does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Surveyed {
    /// Puts a pin in at the middle of the view.
    Put,
    /// Takes the last one out.
    TakeLast,
    /// Takes all out.
    TakeAll,
    /// Draws the heights, or no longer.
    Draw,
    /// Counts what is built, or no longer.
    Build,
    /// Closes the list.
    Close,
}

/// The heights along the way from pin to pin.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Profile {
    /// How far along each place is and how high the ground and what stands on it are there, in
    /// metres.
    places: Vec<(f64, f64, f64)>,
    /// How far along each pin is, in metres.
    pins_m: Vec<f64>,
}

impl Profile {
    /// Reads the heights between `pins`, in order. `ground_m` gives that of the ground at a
    /// place and `top_m` that of the roof over it, in metres, where they are known.
    pub fn read(
        pins: &[Geodetic],
        ground_m: &dyn Fn(Geodetic) -> Option<f64>,
        top_m: &dyn Fn(Geodetic) -> Option<f64>,
    ) -> Self {
        let mut pins_m = vec![0.0];
        for ends in pins.windows(2) {
            if let [from, to] = ends {
                let so_far = pins_m.last().copied().unwrap_or(0.0);
                pins_m.push(so_far + great_circle_distance_m(*from, *to));
            }
        }
        let long_m = pins_m.last().copied().unwrap_or(0.0);
        if pins.len() < 2 || long_m <= 0.0 {
            return Self::default();
        }
        let mut leg = 0;
        let mut places = Vec::with_capacity(PLACES);
        for place in 0..PLACES {
            let along_m = long_m * place as f64 / (PLACES - 1) as f64;
            while leg + 2 < pins_m.len() && pins_m.get(leg + 1).is_some_and(|m| *m < along_m) {
                leg += 1;
            }
            let (Some(from), Some(to)) = (pins.get(leg), pins.get(leg + 1)) else {
                break;
            };
            let (Some(from_m), Some(to_m)) = (pins_m.get(leg), pins_m.get(leg + 1)) else {
                break;
            };
            let share = (along_m - from_m) / (to_m - from_m).max(1e-6);
            let at = between(*from, *to, share.clamp(0.0, 1.0));
            // Where no ground has come yet there is nothing to tell.
            if let Some(ground_m) = ground_m(at) {
                places.push((
                    along_m,
                    ground_m,
                    top_m(at).unwrap_or(ground_m).max(ground_m),
                ));
            }
        }
        Self { places, pins_m }
    }

    /// What there is to say of them: how high and low it gets, how much it climbs and falls
    /// on the way, and how steep it is at the most.
    pub fn words(&self) -> Vec<String> {
        let heights = || self.places.iter().map(|place| place.1);
        let (Some(high_m), Some(low_m)) = (
            heights().max_by(f64::total_cmp),
            heights().min_by(f64::total_cmp),
        ) else {
            return Vec::new();
        };
        let (mut up_m, mut down_m) = (0.0, 0.0);
        for pair in self.places.windows(2) {
            if let [from, to] = pair {
                let climb_m = to.1 - from.1;
                up_m += climb_m.max(0.0);
                down_m += (-climb_m).max(0.0);
            }
        }
        let mut words = vec![
            format!("Ground from {low_m:.0} m to {high_m:.0} m"),
            format!("In all {up_m:.0} m up and {down_m:.0} m down"),
            format!("Steepest slope {:.0}%", self.steepest() * 100.0),
        ];
        let tallest = self
            .places
            .iter()
            .map(|(_, ground_m, top_m)| top_m - ground_m)
            .max_by(f64::total_cmp)
            .filter(|tall_m| *tall_m >= 1.0);
        words.extend(tallest.map(|tall_m| format!("Tallest building {tall_m:.0} m")));
        words
    }

    /// The steepest slope over a stretch long enough to count, as a share.
    fn steepest(&self) -> f64 {
        let mut steepest: f64 = 0.0;
        let mut first = 0;
        for (at, (along_m, height_m, _)) in self.places.iter().enumerate() {
            while first + 1 < at
                && self
                    .places
                    .get(first + 1)
                    .is_some_and(|next| along_m - next.0 >= SLOPE_OVER_M)
            {
                first += 1;
            }
            if let Some((from_m, from_height_m, _)) = self.places.get(first)
                && along_m - from_m >= SLOPE_OVER_M
            {
                steepest = steepest.max((height_m - from_height_m).abs() / (along_m - from_m));
            }
        }
        steepest
    }

    /// The heights as a picture with a column to each place, the first pin at its left.
    fn picture(&self) -> (u32, Arc<[u8]>) {
        let wide = PLACES as u32;
        let low_m = self.places.iter().map(|it| it.1).fold(f64::MAX, f64::min);
        let high_m = self.places.iter().map(|it| it.2).fold(f64::MIN, f64::max);
        let span_m = (high_m - low_m).max(LEAST_SPAN_M);
        let long_m = self.pins_m.last().copied().unwrap_or(1.0).max(1e-6);
        // The lowest ground stands a little over the lower edge.
        let row = |height_m: f64| {
            let share = (height_m - low_m) / span_m * 0.84 + 0.08;
            (f64::from(HIGH_PX) * (1.0 - share)) as u32
        };
        let column = |along_m: f64| (along_m / long_m * f64::from(wide - 1)).round() as u32;
        let mut rows = vec![None; PLACES];
        for (along_m, ground_m, top_m) in &self.places {
            if let Some(at) = rows.get_mut(column(*along_m) as usize) {
                *at = Some((row(*ground_m), row(*top_m)));
            }
        }
        let at_pins: Vec<u32> = self.pins_m.iter().map(|along_m| column(*along_m)).collect();
        let mut rgba = Vec::with_capacity((wide * HIGH_PX * 4) as usize);
        for y in 0..HIGH_PX {
            for (x, heights) in rows.iter().enumerate() {
                rgba.extend(match heights {
                    _ if at_pins.contains(&(x as u32)) && y % 4 < 3 => AT_PIN,
                    Some((ground, _)) if y >= *ground => GROUND,
                    Some((_, top)) if y >= *top => BUILT,
                    _ => BEHIND,
                });
            }
        }
        (wide, rgba.into())
    }
}

/// The place a share of the way from one to another along the surface, 0 to 1.
fn between(from: Geodetic, to: Geodetic, share: f64) -> Geodetic {
    let (a, b) = (from.to_ecef(), to.to_ecef());
    // Nearly evenly spaced, which is enough for a way that is short against the globe.
    let at = Geodetic::from_ecef(a + (b - a) * share);
    Geodetic::new(at.latitude_rad, at.longitude_rad, 0.0)
}

/// The list and the picture of the heights.
#[derive(Debug)]
pub struct Survey {
    is_open: bool,
    draws: bool,
    counts_built: bool,
    /// What there is to say about the last choice.
    said: String,
    profile: Profile,
    /// The pins it was read for and how long ago, in seconds.
    read_for: (Vec<Geodetic>, f64),
    picture: Option<(u32, Arc<[u8]>)>,
    revision: u64,
}

impl Default for Survey {
    fn default() -> Self {
        Self {
            is_open: false,
            draws: true,
            counts_built: true,
            said: String::new(),
            profile: Profile::default(),
            read_for: (Vec::new(), 0.0),
            picture: None,
            revision: 0,
        }
    }
}

impl Survey {
    /// Opens the list.
    pub fn open(&mut self) {
        self.is_open = true;
        self.said.clear();
    }

    /// Whether the list is open and the keys are for it.
    pub fn is_open(&self) -> bool {
        self.is_open
    }

    /// The lines of the list.
    pub fn lines(&self, pins: &Pins) -> Vec<String> {
        let said = if self.said.is_empty() {
            pins.measure()
        } else {
            self.said.clone()
        };
        let on = |on: bool| if on { "on" } else { "off" };
        let mut lines = vec![
            SURVEY_HEADING.to_owned(),
            said,
            "1 Put a pin in the middle of the view".to_owned(),
            "2 Take the last pin out".to_owned(),
            "3 Take all pins out".to_owned(),
            format!("4 Draw the heights between pins: {}", on(self.draws)),
            format!("5 With the buildings: {}", on(self.counts_built)),
        ];
        // What was read is told here whole, for whoever has it read out.
        lines.extend(self.profile.words());
        lines.push("0 Close".to_owned());
        lines
    }

    /// What a key does in the open list.
    pub fn press(&mut self, key: Key) -> Option<Surveyed> {
        let done = match key {
            Key::Digit1 | Key::K => Surveyed::Put,
            Key::Digit2 => Surveyed::TakeLast,
            Key::Digit3 => Surveyed::TakeAll,
            Key::Digit4 => {
                self.draws = !self.draws;
                Surveyed::Draw
            }
            Key::Digit5 => {
                self.counts_built = !self.counts_built;
                self.read_for.0.clear();
                Surveyed::Build
            }
            Key::Digit0 | Key::P | Key::Escape | Key::Backspace => {
                self.is_open = false;
                Surveyed::Close
            }
            _ => return None,
        };
        self.said.clear();
        Some(done)
    }

    /// Says something about the last choice at the top of the list.
    pub fn say(&mut self, words: &str) {
        words.clone_into(&mut self.said);
    }

    /// Reads the heights again when the pins are others, and now and then while they are
    /// not. `elapsed_s` is the time since the last time, in seconds.
    pub fn follow(
        &mut self,
        pins: &Pins,
        elapsed_s: f64,
        ground_m: &dyn Fn(Geodetic) -> Option<f64>,
        top_m: &dyn Fn(Geodetic) -> Option<f64>,
    ) {
        let places: Vec<Geodetic> = pins.signs().iter().map(|pin| pin.at).collect();
        self.read_for.1 += elapsed_s.max(0.0);
        if places == self.read_for.0 && self.read_for.1 < KEPT_S {
            return;
        }
        let none = |_: Geodetic| None;
        let top_m = if self.counts_built { top_m } else { &none };
        let profile = Profile::read(&places, ground_m, top_m);
        self.read_for = (places, 0.0);
        if profile != self.profile || self.picture.is_none() {
            self.picture = (!profile.places.is_empty()).then(|| profile.picture());
            self.revision += 1;
            self.profile = profile;
        }
    }

    /// The picture of the heights with what there is to say of them, if there are two pins.
    /// In a low window there is room for only one line over it.
    pub fn widgets(&self, high_px: f32) -> Vec<PlacedWidget> {
        let Some((wide, rgba)) = self.picture.as_ref().filter(|_| self.draws) else {
            return Vec::new();
        };
        let [left, bottom] = AT_PX;
        let mut widgets = vec![PlacedWidget {
            anchor: Anchor::BottomLeft,
            offset_px: [left, bottom],
            widget: Widget::Image {
                width_px: *wide,
                height_px: HIGH_PX,
                revision: REVISION + self.revision,
                rgba: Arc::clone(rgba),
            },
        }];
        let long_m = self.profile.pins_m.last().copied().unwrap_or(0.0);
        let mut lines = self.profile.words();
        lines.insert(0, format!("Along the way {}", far(long_m)));
        if is_low(high_px) {
            lines = self.profile.words().into_iter().skip(1).take(1).collect();
        }
        let count = lines.len() as f32;
        // What stands at the bottom is told where its own bottom is.
        let over = bottom - HIGH_PX as f32 + WORDS_PX;
        for (at, text) in lines.into_iter().enumerate() {
            widgets.push(PlacedWidget {
                anchor: Anchor::BottomLeft,
                offset_px: [left, over - (count - at as f32) * WORDS_PX * 1.35],
                widget: Widget::Text {
                    text,
                    size_px: WORDS_PX,
                    color: WORDS,
                },
            });
        }
        widgets
    }
}

/// Whether a window so high, in logical pixels, is as low as that of a phone on its side.
pub(super) fn is_low(high_px: f32) -> bool {
    high_px < LOW_PX
}

/// As many of the sentences of what is told as a window so wide has room for, in logical
/// pixels: the first at least. Other languages take more room than this one.
pub(super) fn fitting(words: &str, wide_px: f32) -> &str {
    let mut fits = words;
    while text_width_px(fits, TOLD_PX) * LONGER > wide_px
        && let Some((fewer, _)) = fits.rsplit_once(". ")
    {
        fits = fewer;
    }
    fits
}

/// What the list and the picture say of a hill with a building on it, for the phrase books.
#[cfg(test)]
pub(crate) fn survey_lines() -> Vec<String> {
    let mut pins = Pins::default();
    for north in [34.0, 34.001] {
        pins.add(Geodetic::from_degrees(north, -118.5, 0.0));
    }
    let mut survey = Survey::default();
    survey.follow(&pins, 1.0, &|at| Some(at.latitude_deg()), &|_| Some(90.0));
    let mut lines = survey.lines(&pins);
    lines.extend(
        survey
            .widgets(720.0)
            .iter()
            .filter_map(|placed| match &placed.widget {
                Widget::Text { text, .. } => Some(text.clone()),
                _ => None,
            }),
    );
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_narrow_window_is_told_as_much_as_it_has_room_for() {
        let said = "Pin 3 is in the map. Pin 2 to pin 3: 7.34 km, 13 m down. All 3: 7.59 km";
        assert_eq!(fitting(said, 1_280.0), said);
        assert_eq!(fitting(said, 500.0), "Pin 3 is in the map");
        assert_eq!(fitting("Pin 1 is in the map", 20.0), "Pin 1 is in the map");
    }

    fn pins(count: usize) -> Pins {
        let mut pins = Pins::default();
        for at in 0..count {
            // A thousandth of a degree north is 111 m.
            pins.add(Geodetic::from_degrees(
                34.0 + at as f64 * 0.001,
                -118.5,
                0.0,
            ));
        }
        pins
    }

    /// A hill of 20 m halfway between the first two pins, and a level street on.
    fn hill_m(at: Geodetic) -> Option<f64> {
        let along = (at.latitude_deg() - 34.0) * 1_000.0;
        Some(5.0 + 20.0 * (1.0 - (along - 0.5).abs() * 2.0).max(0.0))
    }

    /// A building of 30 m in the middle of the second stretch.
    fn roof_m(at: Geodetic) -> Option<f64> {
        let along = (at.latitude_deg() - 34.0) * 1_000.0;
        (1.4..1.6).contains(&along).then_some(35.0)
    }

    #[test]
    fn a_hill_between_pins_is_measured_though_both_are_as_high() {
        let mut survey = Survey::default();
        survey.follow(&pins(1), 0.1, &hill_m, &roof_m);
        assert!(
            survey.widgets(720.0).is_empty(),
            "one pin has nothing between"
        );
        survey.follow(&pins(3), 0.1, &hill_m, &roof_m);
        assert_eq!(
            survey.profile.words(),
            [
                "Ground from 5 m to 25 m",
                "In all 20 m up and 20 m down",
                "Steepest slope 36%",
                "Tallest building 30 m",
            ]
        );
        let widgets = survey.widgets(720.0);
        assert_eq!(widgets.len(), 6);
        let Widget::Image { rgba, .. } = &widgets[0].widget else {
            panic!("the picture comes first");
        };
        let share = |color: [u8; 4]| {
            let count = rgba.chunks(4).filter(|it| **it == color).count();
            count as f64 / (PLACES * HIGH_PX as usize) as f64
        };
        assert!((0.15..0.4).contains(&share(GROUND)), "{}", share(GROUND));
        assert!((0.05..0.12).contains(&share(BUILT)), "{}", share(BUILT));
        assert!(share(AT_PIN) > 0.005);
    }

    #[test]
    fn nothing_is_told_of_ground_that_has_not_come() {
        let mut survey = Survey::default();
        survey.follow(&pins(2), 0.1, &|_| None, &|_| None);
        assert!(survey.widgets(720.0).is_empty() && survey.profile.words().is_empty());
        // It is read again after a while.
        survey.follow(&pins(2), 0.1, &hill_m, &|_| None);
        assert!(survey.widgets(720.0).is_empty());
        survey.follow(&pins(2), KEPT_S, &hill_m, &|_| None);
        assert_eq!(survey.widgets(720.0).len(), 5);
    }

    #[test]
    fn the_list_does_what_it_says() {
        let mut survey = Survey::default();
        survey.open();
        assert_eq!(survey.press(Key::Digit1), Some(Surveyed::Put));
        assert_eq!(survey.press(Key::W), None);
        survey.follow(&pins(3), 0.1, &hill_m, &roof_m);
        assert_eq!(survey.lines(&pins(3)).len(), 12);
        survey.press(Key::Digit5);
        survey.follow(&pins(3), 0.1, &hill_m, &roof_m);
        assert_eq!(survey.profile.words().len(), 3);
        survey.press(Key::Digit4);
        assert!(survey.widgets(720.0).is_empty());
        assert_eq!(survey.press(Key::Digit0), Some(Surveyed::Close));
        assert!(!survey.is_open());
    }
}
